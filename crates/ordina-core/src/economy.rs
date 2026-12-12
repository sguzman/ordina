//! C02 closed cash and goods transaction model. No credit, taxes or pricing policy.
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AccountId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommodityId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommandId(pub u64);

pub const RESIDENT: AccountId = AccountId(1);
pub const SHOP: AccountId = AccountId(2);
pub const MILK: CommodityId = CommodityId(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Transfer {
        from: AccountId,
        to: AccountId,
        amount: u64,
    },
    Purchase {
        buyer: AccountId,
        seller: AccountId,
        commodity: CommodityId,
        quantity: u64,
        unit_price: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    pub id: CommandId,
    pub action: Action,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub tick: u64,
    pub command: Command,
    pub debit: AccountId,
    pub credit: AccountId,
    pub amount: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Committed(Receipt),
    Replayed(Receipt),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reject {
    UnknownAccount,
    UnknownCommodity,
    SameAccount,
    ZeroAmount,
    InsufficientFunds,
    InsufficientStock,
    Overflow,
    IdConflict,
    TimeReversal,
    InvalidSnapshot,
}

impl fmt::Display for Reject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Reject {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Economy {
    cash: BTreeMap<AccountId, u64>,
    stock: BTreeMap<(AccountId, CommodityId), u64>,
    journal: Vec<Receipt>,
    committed: BTreeMap<CommandId, Receipt>,
}

impl Economy {
    pub fn fixture() -> Self {
        Self {
            cash: BTreeMap::from([(RESIDENT, 100), (SHOP, 50)]),
            stock: BTreeMap::from([((RESIDENT, MILK), 0), ((SHOP, MILK), 10)]),
            journal: Vec::new(),
            committed: BTreeMap::new(),
        }
    }

    pub(crate) fn genesis(accounts: &[(AccountId, u64, u64)]) -> Self {
        Self {
            cash: accounts.iter().map(|&(id, cash, _)| (id, cash)).collect(),
            stock: accounts
                .iter()
                .map(|&(id, _, stock)| ((id, MILK), stock))
                .collect(),
            journal: Vec::new(),
            committed: BTreeMap::new(),
        }
    }

    /// Construct a bounded multi-commodity ledger with zero initial inventory.
    pub(crate) fn multi_genesis(
        accounts: &[(AccountId, u64)],
        commodities: &[CommodityId],
    ) -> Result<Self, Reject> {
        let mut cash = BTreeMap::new();
        let mut stock = BTreeMap::new();
        for &(id, balance) in accounts {
            if cash.insert(id, balance).is_some() {
                return Err(Reject::InvalidSnapshot);
            }
            for &commodity in commodities {
                if stock.insert((id, commodity), 0).is_some() {
                    return Err(Reject::InvalidSnapshot);
                }
            }
        }
        Ok(Self {
            cash,
            stock,
            journal: Vec::new(),
            committed: BTreeMap::new(),
        })
    }

    /// Atomic checked inventory recipe or boundary flow. Caller journals the named operation.
    /// Each entry is (commodity, removed, added); duplicates are rejected before mutation.
    pub(crate) fn inventory_flow(
        &mut self,
        account: AccountId,
        changes: &[(CommodityId, u64, u64)],
    ) -> Result<(), Reject> {
        if self.cash(account).is_none() {
            return Err(Reject::UnknownAccount);
        }
        let mut next = BTreeMap::new();
        if changes.is_empty() {
            return Err(Reject::ZeroAmount);
        }
        for &(commodity, removed, added) in changes {
            if removed == 0 && added == 0 {
                return Err(Reject::ZeroAmount);
            }
            let current = self
                .stock(account, commodity)
                .ok_or(Reject::UnknownCommodity)?;
            let balance = current
                .checked_sub(removed)
                .ok_or(Reject::InsufficientStock)?
                .checked_add(added)
                .ok_or(Reject::Overflow)?;
            if next.insert(commodity, balance).is_some() {
                return Err(Reject::InvalidSnapshot);
            }
        }
        for (commodity, balance) in next {
            self.stock.insert((account, commodity), balance);
        }
        Ok(())
    }

    /// Explicit consumption sink; caller records the domain event and quantity.
    pub(crate) fn consume(&mut self, account: AccountId, quantity: u64) -> Result<(), Reject> {
        if quantity == 0 {
            return Err(Reject::ZeroAmount);
        }
        if self.cash(account).is_none() {
            return Err(Reject::UnknownAccount);
        }
        let stock = self.stock(account, MILK).ok_or(Reject::UnknownCommodity)?;
        let remaining = stock
            .checked_sub(quantity)
            .ok_or(Reject::InsufficientStock)?;
        self.stock.insert((account, MILK), remaining);
        Ok(())
    }

    pub fn cash(&self, account: AccountId) -> Option<u64> {
        self.cash.get(&account).copied()
    }
    pub fn stock(&self, account: AccountId, commodity: CommodityId) -> Option<u64> {
        self.stock.get(&(account, commodity)).copied()
    }
    pub fn journal(&self) -> &[Receipt] {
        &self.journal
    }
    pub fn total_cash(&self) -> u128 {
        self.cash.values().map(|&v| u128::from(v)).sum()
    }
    pub fn total_stock(&self, commodity: CommodityId) -> u128 {
        self.stock
            .iter()
            .filter(|((_, c), _)| *c == commodity)
            .map(|(_, &v)| u128::from(v))
            .sum()
    }

    pub fn apply(&mut self, tick: u64, command: Command) -> Result<Outcome, Reject> {
        if let Some(receipt) = self.committed.get(&command.id) {
            return if receipt.command == command {
                Ok(Outcome::Replayed(*receipt))
            } else {
                Err(Reject::IdConflict)
            };
        }
        if self.journal.last().is_some_and(|r| r.tick > tick) {
            return Err(Reject::TimeReversal);
        }
        let (from, to, amount, goods) = match command.action {
            Action::Transfer { from, to, amount } => (from, to, amount, None),
            Action::Purchase {
                buyer,
                seller,
                commodity,
                quantity,
                unit_price,
            } => {
                if quantity == 0 || unit_price == 0 {
                    return Err(Reject::ZeroAmount);
                }
                let amount = quantity.checked_mul(unit_price).ok_or(Reject::Overflow)?;
                (buyer, seller, amount, Some((commodity, quantity)))
            }
        };
        if amount == 0 {
            return Err(Reject::ZeroAmount);
        }
        if from == to {
            return Err(Reject::SameAccount);
        }
        let debit = self.cash(from).ok_or(Reject::UnknownAccount)?;
        let credit = self.cash(to).ok_or(Reject::UnknownAccount)?;
        let debit_after = debit.checked_sub(amount).ok_or(Reject::InsufficientFunds)?;
        let credit_after = credit.checked_add(amount).ok_or(Reject::Overflow)?;
        let stock_updates = if let Some((commodity, quantity)) = goods {
            let seller = self.stock(to, commodity).ok_or(Reject::UnknownCommodity)?;
            let buyer = self
                .stock(from, commodity)
                .ok_or(Reject::UnknownCommodity)?;
            Some((
                commodity,
                seller
                    .checked_sub(quantity)
                    .ok_or(Reject::InsufficientStock)?,
                buyer.checked_add(quantity).ok_or(Reject::Overflow)?,
            ))
        } else {
            None
        };
        // Every domain validation and checked calculation precedes mutation.
        self.cash.insert(from, debit_after);
        self.cash.insert(to, credit_after);
        if let Some((commodity, seller, buyer)) = stock_updates {
            self.stock.insert((to, commodity), seller);
            self.stock.insert((from, commodity), buyer);
        }
        let receipt = Receipt {
            tick,
            command,
            debit: from,
            credit: to,
            amount,
        };
        self.journal.push(receipt);
        self.committed.insert(command.id, receipt);
        Ok(Outcome::Committed(receipt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buy(id: u64, quantity: u64, unit_price: u64) -> Command {
        Command {
            id: CommandId(id),
            action: Action::Purchase {
                buyer: RESIDENT,
                seller: SHOP,
                commodity: MILK,
                quantity,
                unit_price,
            },
        }
    }

    #[test]
    fn purchase_and_transfer_conserve_and_balance() {
        let mut e = Economy::fixture();
        let Outcome::Committed(r) = e.apply(1, buy(1, 2, 5)).unwrap() else {
            panic!("expected commit")
        };
        assert_eq!((r.debit, r.credit, r.amount), (RESIDENT, SHOP, 10));
        assert_eq!((e.cash(RESIDENT), e.cash(SHOP)), (Some(90), Some(60)));
        assert_eq!(
            (e.stock(RESIDENT, MILK), e.stock(SHOP, MILK)),
            (Some(2), Some(8))
        );
        e.apply(
            2,
            Command {
                id: CommandId(2),
                action: Action::Transfer {
                    from: SHOP,
                    to: RESIDENT,
                    amount: 7,
                },
            },
        )
        .unwrap();
        assert_eq!((e.cash(RESIDENT), e.cash(SHOP)), (Some(97), Some(53)));
        assert_eq!((e.total_cash(), e.total_stock(MILK)), (150, 10));
        assert_eq!(e.journal().len(), 2);
    }

    #[test]
    fn rejection_is_atomic() {
        let mut e = Economy::fixture();
        let before = e.clone();
        for (cmd, reason) in [
            (buy(1, 1, 101), Reject::InsufficientFunds),
            (buy(2, 11, 1), Reject::InsufficientStock),
            (buy(3, 2, u64::MAX), Reject::Overflow),
            (buy(4, 0, 1), Reject::ZeroAmount),
            (buy(5, 1, 0), Reject::ZeroAmount),
            (
                Command {
                    id: CommandId(6),
                    action: Action::Transfer {
                        from: RESIDENT,
                        to: RESIDENT,
                        amount: 1,
                    },
                },
                Reject::SameAccount,
            ),
            (
                Command {
                    id: CommandId(7),
                    action: Action::Transfer {
                        from: RESIDENT,
                        to: AccountId(99),
                        amount: 1,
                    },
                },
                Reject::UnknownAccount,
            ),
            (
                Command {
                    id: CommandId(8),
                    action: Action::Purchase {
                        buyer: RESIDENT,
                        seller: SHOP,
                        commodity: CommodityId(99),
                        quantity: 1,
                        unit_price: 1,
                    },
                },
                Reject::UnknownCommodity,
            ),
        ] {
            assert_eq!(e.apply(1, cmd), Err(reason));
            assert_eq!(e, before);
        }
    }

    #[test]
    fn destination_overflows_are_atomic() {
        let mut e = Economy::fixture();
        e.cash.insert(SHOP, u64::MAX);
        let before = e.clone();
        assert_eq!(e.apply(1, buy(1, 1, 1)), Err(Reject::Overflow));
        assert_eq!(e, before);
        e.cash.insert(SHOP, 50);
        e.stock.insert((RESIDENT, MILK), u64::MAX);
        let before = e.clone();
        assert_eq!(e.apply(1, buy(1, 1, 1)), Err(Reject::Overflow));
        assert_eq!(e, before);
    }

    #[test]
    fn duplicate_ids_and_ordering() {
        let mut e = Economy::fixture();
        let Outcome::Committed(r) = e.apply(3, buy(1, 1, 5)).unwrap() else {
            panic!("expected commit")
        };
        let before = e.clone();
        assert_eq!(e.apply(9, buy(1, 1, 5)), Ok(Outcome::Replayed(r)));
        assert_eq!(e.apply(9, buy(1, 2, 5)), Err(Reject::IdConflict));
        assert_eq!(e.apply(2, buy(2, 1, 5)), Err(Reject::TimeReversal));
        assert_eq!(e, before);
        assert_eq!(e.apply(4, buy(2, 100, 1)), Err(Reject::InsufficientFunds));
        assert!(matches!(
            e.apply(4, buy(2, 1, 5)),
            Ok(Outcome::Committed(_))
        ));
    }
}
