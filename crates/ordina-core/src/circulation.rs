//! E01 daily stock-flow fixture. Shares C02 transaction authority; no second cash ledger.
use crate::economy::{
    AccountId, Action, Command, CommandId, CommodityId, Economy, Reject, MILK, RESIDENT, SHOP,
};

pub const PRODUCER: AccountId = AccountId(3);
pub const REGION: AccountId = AccountId(4);
pub const HOUSEHOLDS: [AccountId; 3] = [AccountId(10), AccountId(11), AccountId(12)];
pub const BREAD: CommodityId = CommodityId(2);
pub const INPUT: CommodityId = CommodityId(3);
pub const GOODS: [CommodityId; 2] = [MILK, BREAD];
const MAGIC: &[u8; 8] = b"ORDE0001";
pub const MAX_DAYS: u64 = 365;
const CAPACITY: u64 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub regional_cash: u64,
    pub producer_cash: u64,
    pub shop_cash: u64,
    pub household_cash: [u64; 3],
}
impl Default for Config {
    fn default() -> Self {
        Self {
            regional_cash: 10_000,
            producer_cash: 100,
            shop_cash: 100,
            household_cash: [12; 3],
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Advance(u64),
    SupplyCapacity(u64),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    RawPurchase,
    Wholesale,
    ExportSale,
    Wage,
    Retail,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Capacity(u64),
    Trade {
        purpose: Purpose,
        action: Action,
        result: Result<CommandId, Reject>,
    },
    Import {
        quantity: u64,
        result: Result<(), Reject>,
    },
    Production {
        batches: u64,
        result: Result<(), Reject>,
    },
    Export {
        commodity: CommodityId,
        quantity: u64,
    },
    Consumption {
        household: AccountId,
        commodity: CommodityId,
        result: Result<(), Reject>,
    },
    IdleWork,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub id: u64,
    pub day: u64,
    pub kind: Kind,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub imported: u128,
    pub input_used: u128,
    pub produced: [u128; 2],
    pub exported: [u128; 2],
    pub consumed: [u128; 2],
    pub unmet: [u128; 2],
    pub paid_shifts: u64,
    pub missed_wages: u64,
    pub idle_days: u64,
    pub wholesale_revenue: u128,
    pub export_revenue: u128,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Circulation {
    config: Config,
    day: u64,
    supply_capacity: u64,
    economy: Economy,
    initial_cash: u128,
    stats: Stats,
    events: Vec<Event>,
    inputs: Vec<Input>,
}
impl Circulation {
    pub fn new(config: Config) -> Result<Self, Reject> {
        let mut accounts = vec![
            (RESIDENT, 100),
            (SHOP, config.shop_cash),
            (PRODUCER, config.producer_cash),
            (REGION, config.regional_cash),
        ];
        accounts.extend(HOUSEHOLDS.into_iter().zip(config.household_cash));
        let economy = Economy::multi_genesis(&accounts, &[MILK, BREAD, INPUT])?;
        let initial_cash = economy.total_cash();
        Ok(Self {
            config,
            day: 0,
            supply_capacity: CAPACITY,
            economy,
            initial_cash,
            stats: Stats::default(),
            events: Vec::new(),
            inputs: Vec::new(),
        })
    }
    pub fn day(&self) -> u64 {
        self.day
    }
    pub fn economy(&self) -> &Economy {
        &self.economy
    }
    pub fn stats(&self) -> Stats {
        self.stats
    }
    pub fn events(&self) -> &[Event] {
        &self.events
    }
    pub fn balanced(&self) -> bool {
        self.economy.total_cash() == self.initial_cash
            && self.economy.total_stock(INPUT) + self.stats.input_used == self.stats.imported
            && GOODS.iter().enumerate().all(|(i, &good)| {
                self.economy.total_stock(good) + self.stats.exported[i] + self.stats.consumed[i]
                    == self.stats.produced[i]
            })
            && self.stats.input_used == self.stats.produced.iter().sum::<u128>()
    }
    fn stock(&self, account: AccountId, commodity: CommodityId) -> u64 {
        self.economy.stock(account, commodity).unwrap()
    }
    fn emit(&mut self, kind: Kind) {
        self.events.push(Event {
            id: self.events.len() as u64 + 1,
            day: self.day,
            kind,
        });
    }
    fn trade(&mut self, purpose: Purpose, action: Action) -> bool {
        let id = CommandId(self.economy.journal().len() as u64 + 1);
        let result = self
            .economy
            .apply(self.day, Command { id, action })
            .map(|_| id);
        self.emit(Kind::Trade {
            purpose,
            action,
            result,
        });
        result.is_ok()
    }
    fn purchase(
        &mut self,
        purpose: Purpose,
        buyer: AccountId,
        seller: AccountId,
        commodity: CommodityId,
        quantity: u64,
        unit_price: u64,
    ) -> bool {
        self.trade(
            purpose,
            Action::Purchase {
                buyer,
                seller,
                commodity,
                quantity,
                unit_price,
            },
        )
    }
    fn step(&mut self) {
        self.day += 1;
        // 1. Explicit upstream input into bounded regional warehouse.
        let imported = self
            .supply_capacity
            .min(CAPACITY.saturating_sub(self.stock(REGION, INPUT)));
        if imported > 0 {
            let result = self.economy.inventory_flow(REGION, &[(INPUT, 0, imported)]);
            self.emit(Kind::Import {
                quantity: imported,
                result,
            });
            if result.is_ok() {
                self.stats.imported += u128::from(imported);
            }
        }
        // 2. Producer buys inputs up to capacity (actual transaction can fail).
        let wanted = CAPACITY.saturating_sub(self.stock(PRODUCER, INPUT));
        if wanted > 0 {
            let quantity = wanted.min(self.stock(REGION, INPUT));
            if quantity > 0 {
                self.purchase(Purpose::RawPurchase, PRODUCER, REGION, INPUT, quantity, 1);
            }
        }
        // 3. One batch consumes two input units and creates one unit of each good.
        let batches = 6
            .min(self.stock(PRODUCER, INPUT) / 2)
            .min(CAPACITY.saturating_sub(self.stock(PRODUCER, MILK)))
            .min(CAPACITY.saturating_sub(self.stock(PRODUCER, BREAD)));
        let mut worked = false;
        if batches > 0 {
            let result = self.economy.inventory_flow(
                PRODUCER,
                &[
                    (INPUT, 2 * batches, 0),
                    (MILK, 0, batches),
                    (BREAD, 0, batches),
                ],
            );
            self.emit(Kind::Production { batches, result });
            if result.is_ok() {
                worked = true;
                self.stats.input_used += u128::from(2 * batches);
                for p in &mut self.stats.produced {
                    *p += u128::from(batches);
                }
            }
        }
        if !worked {
            self.stats.idle_days += 1;
            self.emit(Kind::IdleWork);
        }
        // 4. Local wholesale and bounded regional export sales. No money creation.
        for (i, good) in GOODS.into_iter().enumerate() {
            let local = 3u64
                .saturating_sub(self.stock(SHOP, good))
                .min(self.stock(PRODUCER, good));
            if local > 0 && self.purchase(Purpose::Wholesale, SHOP, PRODUCER, good, local, 5) {
                self.stats.wholesale_revenue += u128::from(local) * 5;
            }
            let export = 3.min(self.stock(PRODUCER, good));
            if export > 0 && self.purchase(Purpose::ExportSale, REGION, PRODUCER, good, export, 4) {
                // Guaranteed by the just-committed purchase; export leaves modeled inventories.
                self.economy
                    .inventory_flow(REGION, &[(good, export, 0)])
                    .expect("committed export stock");
                self.emit(Kind::Export {
                    commodity: good,
                    quantity: export,
                });
                self.stats.exported[i] += u128::from(export);
                self.stats.export_revenue += u128::from(export) * 4;
            }
        }
        // 5. Fixed assigned work, payment from actual producer cash, no hiring yet.
        if worked {
            for household in HOUSEHOLDS {
                if self.trade(
                    Purpose::Wage,
                    Action::Transfer {
                        from: PRODUCER,
                        to: household,
                        amount: 12,
                    },
                ) {
                    self.stats.paid_shifts += 1;
                } else {
                    self.stats.missed_wages += 1;
                }
            }
        }
        // 6. Each household attempts one unit of each essential and consumes it if present.
        for household in HOUSEHOLDS {
            for (i, good) in GOODS.into_iter().enumerate() {
                if self.stock(household, good) == 0 {
                    self.purchase(Purpose::Retail, household, SHOP, good, 1, 6);
                }
                let result = self.economy.inventory_flow(household, &[(good, 1, 0)]);
                self.emit(Kind::Consumption {
                    household,
                    commodity: good,
                    result,
                });
                if result.is_ok() {
                    self.stats.consumed[i] += 1;
                } else {
                    self.stats.unmet[i] += 1;
                }
            }
        }
        assert!(self.balanced(), "stock-flow invariant violated");
        self.inputs.push(Input::Advance(1));
    }
    pub fn apply(&mut self, input: Input) -> Result<(), Reject> {
        match input {
            Input::Advance(days) => {
                if self.day.checked_add(days).is_none_or(|end| end > MAX_DAYS) {
                    return Err(Reject::Overflow);
                }
                for _ in 0..days {
                    self.step();
                }
                return Ok(());
            }
            Input::SupplyCapacity(capacity) => {
                if capacity > CAPACITY {
                    return Err(Reject::InvalidSnapshot);
                }
                self.supply_capacity = capacity;
                self.emit(Kind::Capacity(capacity));
            }
        }
        self.inputs.push(input);
        Ok(())
    }
    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for v in [
            self.config.regional_cash,
            self.config.producer_cash,
            self.config.shop_cash,
            self.config.household_cash[0],
            self.config.household_cash[1],
            self.config.household_cash[2],
            self.inputs.len() as u64,
        ] {
            bytes.extend(v.to_le_bytes());
        }
        for &input in &self.inputs {
            let (tag, value) = match input {
                Input::Advance(v) => (0u64, v),
                Input::SupplyCapacity(v) => (1, v),
            };
            bytes.extend(tag.to_le_bytes());
            bytes.extend(value.to_le_bytes());
        }
        bytes
    }
    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        if bytes.len() < 64 || &bytes[..8] != MAGIC {
            return Err(Reject::InvalidSnapshot);
        }
        let mut header = [0u64; 7];
        for (dst, src) in header.iter_mut().zip(bytes[8..64].as_chunks::<8>().0) {
            *dst = u64::from_le_bytes(*src);
        }
        let [regional_cash, producer_cash, shop_cash, a, b, c, count] = header;
        let (records, rest) = bytes[64..].as_chunks::<16>();
        if !rest.is_empty() || records.len() as u64 != count {
            return Err(Reject::InvalidSnapshot);
        }
        let mut world = Self::new(Config {
            regional_cash,
            producer_cash,
            shop_cash,
            household_cash: [a, b, c],
        })?;
        for record in records {
            let [tag, value] = record.as_chunks::<8>().0 else {
                return Err(Reject::InvalidSnapshot);
            };
            let input = match (u64::from_le_bytes(*tag), u64::from_le_bytes(*value)) {
                (0, 1) => Input::Advance(1),
                (1, v) => Input::SupplyCapacity(v),
                _ => return Err(Reject::InvalidSnapshot),
            };
            world.apply(input).map_err(|_| Reject::InvalidSnapshot)?;
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renewable_baseline_has_activity_in_late_window() {
        let mut w = Circulation::new(Config::default()).unwrap();
        w.apply(Input::Advance(60)).unwrap();
        let earlier = w.stats();
        w.apply(Input::Advance(30)).unwrap();
        let s = w.stats();
        assert_eq!(s.consumed, [270, 270]);
        assert_eq!(s.unmet, [0, 0]);
        assert_eq!(s.paid_shifts - earlier.paid_shifts, 90);
        assert_eq!(s.export_revenue - earlier.export_revenue, 720);
        assert_eq!(s.consumed[0] - earlier.consumed[0], 90);
        assert_eq!(w.economy().cash(REGION), Some(8920));
        assert_eq!(w.economy().cash(PRODUCER), Some(640));
        assert!(w.balanced());
        assert_eq!(Circulation::restore(&w.snapshot()).unwrap(), w);
    }
    #[test]
    fn matched_interruption_and_recovery() {
        let mut w = Circulation::new(Config::default()).unwrap();
        w.apply(Input::Advance(30)).unwrap();
        w.apply(Input::SupplyCapacity(0)).unwrap();
        w.apply(Input::Advance(30)).unwrap();
        assert_eq!(w.stats().idle_days, 30);
        assert_eq!(w.stats().unmet, [90, 90]);
        let mut resumed = Circulation::restore(&w.snapshot()).unwrap();
        for model in [&mut w, &mut resumed] {
            model.apply(Input::SupplyCapacity(12)).unwrap();
            model.apply(Input::Advance(30)).unwrap();
            assert!(model.balanced());
        }
        assert_eq!(w, resumed);
        assert_eq!(w.stats().consumed, [180, 180]);
        assert_eq!(w.stats().paid_shifts, 180);
    }
    #[test]
    fn finite_boundary_and_failed_wages_no_bailout() {
        let mut w = Circulation::new(Config {
            regional_cash: 0,
            producer_cash: 12,
            shop_cash: 0,
            household_cash: [0; 3],
        })
        .unwrap();
        w.apply(Input::Advance(90)).unwrap();
        assert!(w.balanced());
        assert!(w.stats().missed_wages > 0);
        assert!(w.stats().idle_days > 0);
        assert!(w.stats().unmet[0] > 0);
        assert!(w.events().iter().any(|e| matches!(
            e.kind,
            Kind::Trade {
                result: Err(Reject::InsufficientFunds),
                ..
            }
        )));
        assert_eq!(w.economy().total_cash(), 112);
    }
    #[test]
    fn atomic_recipe_and_invalid_input() {
        let mut e = Economy::multi_genesis(&[(PRODUCER, 1)], &[INPUT, MILK, BREAD]).unwrap();
        e.inventory_flow(PRODUCER, &[(INPUT, 0, 4), (BREAD, 0, u64::MAX)])
            .unwrap();
        let before = e.clone();
        assert_eq!(
            e.inventory_flow(PRODUCER, &[(INPUT, 2, 0), (MILK, 0, 1), (BREAD, 0, 1)]),
            Err(Reject::Overflow)
        );
        assert_eq!(e, before);
        assert_eq!(
            e.inventory_flow(PRODUCER, &[(INPUT, 5, 0), (MILK, 0, 1)]),
            Err(Reject::InsufficientStock)
        );
        assert_eq!(e, before);
        assert!(e
            .inventory_flow(PRODUCER, &[(INPUT, 1, 0), (INPUT, 1, 0)])
            .is_err());
        assert_eq!(e, before);
        let mut w = Circulation::new(Config::default()).unwrap();
        let before = w.clone();
        assert!(w.apply(Input::SupplyCapacity(13)).is_err());
        assert!(w.apply(Input::Advance(MAX_DAYS + 1)).is_err());
        assert_eq!(w, before);
        w.apply(Input::Advance(5)).unwrap();
        let bytes = w.snapshot();
        assert!(Circulation::restore(&bytes[..bytes.len() - 1]).is_err());
        let mut other = Circulation::new(Config::default()).unwrap();
        for _ in 0..5 {
            other.apply(Input::Advance(1)).unwrap();
        }
        assert_eq!(w, other);
    }
}
