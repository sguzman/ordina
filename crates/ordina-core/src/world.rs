//! Versioned C02 fixture replay envelope, separate from C01 kernel snapshots.
use crate::{economy::*, Kernel, KernelError, SNAPSHOT_LEN};

const MAGIC: &[u8; 8] = b"ORDW0002";
const RECORD_LEN: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct World {
    clock: Kernel,
    economy: Economy,
}

impl World {
    pub fn fixture(seed: u64) -> Self {
        Self {
            clock: Kernel::new(seed),
            economy: Economy::fixture(),
        }
    }
    pub fn tick(&self) -> u64 {
        self.clock.tick()
    }
    pub fn advance(&mut self, ticks: u64) -> Result<(), KernelError> {
        self.clock.advance(ticks)
    }
    pub fn economy(&self) -> &Economy {
        &self.economy
    }
    pub fn apply(&mut self, command: Command) -> Result<Outcome, Reject> {
        self.economy.apply(self.clock.tick(), command)
    }
    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(MAGIC);
        bytes.extend(self.clock.snapshot());
        for receipt in self.economy.journal() {
            let (tag, a, b, c, q, p) = match receipt.command.action {
                Action::Transfer { from, to, amount } => (0, from.0, to.0, 0, amount, 0),
                Action::Purchase {
                    buyer,
                    seller,
                    commodity,
                    quantity,
                    unit_price,
                } => (1, buyer.0, seller.0, commodity.0, quantity, unit_price),
            };
            for v in [receipt.tick, receipt.command.id.0, tag, a, b, c, q, p] {
                bytes.extend(v.to_le_bytes());
            }
        }
        bytes
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        let header = 8 + SNAPSHOT_LEN;
        if bytes.len() < header || &bytes[..8] != MAGIC {
            return Err(Reject::InvalidSnapshot);
        }
        let clock = Kernel::restore(&bytes[8..header]).map_err(|_| Reject::InvalidSnapshot)?;
        let (records, remainder) = bytes[header..].as_chunks::<RECORD_LEN>();
        if !remainder.is_empty() {
            return Err(Reject::InvalidSnapshot);
        }
        let mut economy = Economy::fixture();
        for record in records {
            let mut v = [0u64; 8];
            for (dst, chunk) in v.iter_mut().zip(record.as_chunks::<8>().0) {
                *dst = u64::from_le_bytes(*chunk);
            }
            let [tick, id, tag, a, b, c, q, p] = v;
            if tick > clock.tick() {
                return Err(Reject::InvalidSnapshot);
            }
            let action = match tag {
                0 if c == 0 && p == 0 => Action::Transfer {
                    from: AccountId(a),
                    to: AccountId(b),
                    amount: q,
                },
                1 => Action::Purchase {
                    buyer: AccountId(a),
                    seller: AccountId(b),
                    commodity: CommodityId(c),
                    quantity: q,
                    unit_price: p,
                },
                _ => return Err(Reject::InvalidSnapshot),
            };
            let result = economy
                .apply(
                    tick,
                    Command {
                        id: CommandId(id),
                        action,
                    },
                )
                .map_err(|_| Reject::InvalidSnapshot)?;
            if !matches!(result, Outcome::Committed(_)) {
                return Err(Reject::InvalidSnapshot);
            }
        }
        Ok(Self { clock, economy })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buy(id: u64) -> Command {
        Command {
            id: CommandId(id),
            action: Action::Purchase {
                buyer: RESIDENT,
                seller: SHOP,
                commodity: MILK,
                quantity: 1,
                unit_price: 5,
            },
        }
    }
    #[test]
    fn resume_preserves_clock_ledger_and_idempotence() {
        let mut a = World::fixture(42);
        a.advance(3).unwrap();
        a.apply(buy(1)).unwrap();
        let mut b = World::restore(&a.snapshot()).unwrap();
        assert_eq!(a, b);
        for world in [&mut a, &mut b] {
            world.advance(7).unwrap();
            assert!(matches!(world.apply(buy(1)), Ok(Outcome::Replayed(_))));
            world
                .apply(Command {
                    id: CommandId(2),
                    action: Action::Transfer {
                        from: SHOP,
                        to: RESIDENT,
                        amount: 2,
                    },
                })
                .unwrap();
            world.apply(buy(3)).unwrap();
        }
        assert_eq!(a, b);
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(World::restore(&a.snapshot()).unwrap(), a);
    }

    #[test]
    fn malformed_records_and_duplicate_rejected() {
        let mut w = World::fixture(42);
        w.advance(1).unwrap();
        w.apply(buy(1)).unwrap();
        let bytes = w.snapshot();
        assert!(World::restore(&bytes[..bytes.len() - 1]).is_err());
        let mut invalid = bytes.clone();
        invalid[40] = 2; // receipt from future
        assert!(World::restore(&invalid).is_err());
        let mut invalid = bytes.clone();
        invalid[56] = 9; // invalid tag
        assert!(World::restore(&invalid).is_err());
        let mut duplicate = bytes.clone();
        duplicate.extend(&bytes[40..]);
        assert!(World::restore(&duplicate).is_err());
        assert!(World::restore(&Kernel::new(42).snapshot()).is_err());
    }
}
