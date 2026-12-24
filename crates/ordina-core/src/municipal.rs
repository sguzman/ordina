//! MF01: municipal subledger backed by an existing economic cash account.
pub mod revenues;

use crate::economy::{AccountId, Action, Command, CommandId, Economy, Outcome};
use std::collections::BTreeMap;

const LIMIT: usize = 2048;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FundId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LiabilityId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Account {
    Revenue,
    Cash(Option<FundId>),
    Payable(LiabilityId),
    Expense,
    OpeningEquity,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub debit: Account,
    pub credit: Account,
    pub amount: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Liability {
    pub id: LiabilityId,
    pub creditor: AccountId,
    pub fund: Option<FundId>,
    pub amount: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Receive {
        payer: AccountId,
        fund: Option<FundId>,
        amount: u64,
        command: CommandId,
        tick: u64,
    },
    Allocate {
        fund: FundId,
        amount: u64,
        tick: u64,
    },
    Release {
        fund: FundId,
        amount: u64,
        tick: u64,
    },
    Accrue {
        liability: Liability,
        tick: u64,
    },
    Pay {
        liability: LiabilityId,
        amount: u64,
        command: CommandId,
        tick: u64,
    },
}
impl Event {
    fn tick(self) -> u64 {
        match self {
            Self::Receive { tick, .. }
            | Self::Allocate { tick, .. }
            | Self::Release { tick, .. }
            | Self::Accrue { tick, .. }
            | Self::Pay { tick, .. } => tick,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Amount,
    Funds,
    Unknown,
    Duplicate,
    Time,
    Capacity,
    Economy,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Municipal {
    economy: Economy,
    treasury: AccountId,
    cash: BTreeMap<Option<FundId>, u64>,
    liabilities: BTreeMap<LiabilityId, Liability>,
    entries: Vec<Entry>,
    history: Vec<Event>,
    genesis: Economy,
    opening_funds: BTreeMap<FundId, u64>,
    opening_liabilities: Vec<Liability>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    genesis: Economy,
    treasury: AccountId,
    funds: BTreeMap<FundId, u64>,
    liabilities: Vec<Liability>,
    history: Vec<Event>,
}
impl Municipal {
    pub fn new(
        economy: &Economy,
        treasury: AccountId,
        funds: BTreeMap<FundId, u64>,
        liabilities: Vec<Liability>,
    ) -> Result<Self, Error> {
        let total = economy.cash(treasury).ok_or(Error::Config)?;
        if funds.len() > 256 || liabilities.len() > 256 || funds.keys().any(|f| f.0 == 0) {
            return Err(Error::Config);
        }
        let reserved = funds
            .values()
            .try_fold(0u64, |sum, &v| sum.checked_add(v))
            .ok_or(Error::Config)?;
        let free = total.checked_sub(reserved).ok_or(Error::Funds)?;
        let mut cash = BTreeMap::from([(None, free)]);
        cash.extend(funds.iter().map(|(&id, &v)| (Some(id), v)));
        let mut entries = vec![Entry {
            debit: Account::Cash(None),
            credit: Account::OpeningEquity,
            amount: free,
        }];
        for (&fund, &amount) in &funds {
            entries.push(Entry {
                debit: Account::Cash(Some(fund)),
                credit: Account::OpeningEquity,
                amount,
            });
        }
        let mut owed = BTreeMap::new();
        for &l in &liabilities {
            Self::validate_liability(economy, treasury, &cash, l)?;
            if owed.insert(l.id, l).is_some() {
                return Err(Error::Duplicate);
            }
            entries.push(Entry {
                debit: Account::Expense,
                credit: Account::Payable(l.id),
                amount: l.amount,
            });
        }
        Ok(Self {
            economy: economy.clone(),
            treasury,
            cash,
            liabilities: owed,
            entries,
            history: Vec::new(),
            genesis: economy.clone(),
            opening_funds: funds,
            opening_liabilities: liabilities,
        })
    }
    fn validate_liability(
        e: &Economy,
        treasury: AccountId,
        cash: &BTreeMap<Option<FundId>, u64>,
        l: Liability,
    ) -> Result<(), Error> {
        if l.id.0 == 0
            || l.amount == 0
            || l.creditor == treasury
            || e.cash(l.creditor).is_none()
            || !cash.contains_key(&l.fund)
        {
            return Err(Error::Config);
        }
        Ok(())
    }
    pub fn apply(&mut self, event: Event) -> Result<(), Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        if self.history.last().is_some_and(|e| e.tick() > event.tick()) {
            return Err(Error::Time);
        }
        match event {
            Event::Receive {
                payer,
                fund,
                amount,
                command,
                tick,
            } => {
                if amount == 0 || payer == self.treasury {
                    return Err(Error::Amount);
                }
                let credit = self
                    .cash
                    .get(&fund)
                    .copied()
                    .ok_or(Error::Unknown)?
                    .checked_add(amount)
                    .ok_or(Error::Amount)?;
                let cmd = Command {
                    id: command,
                    action: Action::Transfer {
                        from: payer,
                        to: self.treasury,
                        amount,
                    },
                };
                match self.economy.apply(tick, cmd).map_err(|_| Error::Economy)? {
                    Outcome::Committed(_) => {}
                    Outcome::Replayed(_) => return Err(Error::Duplicate),
                }
                self.cash.insert(fund, credit);
                self.entries.push(Entry {
                    debit: Account::Cash(fund),
                    credit: Account::Revenue,
                    amount,
                });
            }
            Event::Allocate { fund, amount, .. } | Event::Release { fund, amount, .. } => {
                if amount == 0 || fund.0 == 0 {
                    return Err(Error::Amount);
                }
                let (from, to) = if matches!(event, Event::Allocate { .. }) {
                    (None, Some(fund))
                } else {
                    (Some(fund), None)
                };
                if to.is_some() && !self.cash.contains_key(&to) && self.cash.len() >= 257 {
                    return Err(Error::Capacity);
                }
                let debit = self
                    .cash
                    .get(&from)
                    .copied()
                    .ok_or(Error::Unknown)?
                    .checked_sub(amount)
                    .ok_or(Error::Funds)?;
                let credit = self
                    .cash
                    .get(&to)
                    .copied()
                    .unwrap_or(0)
                    .checked_add(amount)
                    .ok_or(Error::Amount)?;
                self.cash.insert(from, debit);
                self.cash.insert(to, credit);
                self.entries.push(Entry {
                    debit: Account::Cash(to),
                    credit: Account::Cash(from),
                    amount,
                });
            }
            Event::Accrue { liability: l, .. } => {
                Self::validate_liability(&self.economy, self.treasury, &self.cash, l)?;
                if self.liabilities.contains_key(&l.id) {
                    return Err(Error::Duplicate);
                }
                self.liabilities.insert(l.id, l);
                self.entries.push(Entry {
                    debit: Account::Expense,
                    credit: Account::Payable(l.id),
                    amount: l.amount,
                });
            }
            Event::Pay {
                liability,
                amount,
                command,
                tick,
            } => {
                if amount == 0 {
                    return Err(Error::Amount);
                }
                let l = *self.liabilities.get(&liability).ok_or(Error::Unknown)?;
                let remaining = l.amount.checked_sub(amount).ok_or(Error::Amount)?;
                let cash = self
                    .cash
                    .get(&l.fund)
                    .copied()
                    .ok_or(Error::Unknown)?
                    .checked_sub(amount)
                    .ok_or(Error::Funds)?;
                let cmd = Command {
                    id: command,
                    action: Action::Transfer {
                        from: self.treasury,
                        to: l.creditor,
                        amount,
                    },
                };
                match self.economy.apply(tick, cmd).map_err(|_| Error::Economy)? {
                    Outcome::Committed(_) => {}
                    Outcome::Replayed(_) => return Err(Error::Duplicate),
                }
                self.cash.insert(l.fund, cash);
                self.liabilities.insert(
                    liability,
                    Liability {
                        amount: remaining,
                        ..l
                    },
                );
                self.entries.push(Entry {
                    debit: Account::Payable(liability),
                    credit: Account::Cash(l.fund),
                    amount,
                });
            }
        }
        self.history.push(event);
        Ok(())
    }
    pub fn cash(&self, fund: Option<FundId>) -> Option<u64> {
        self.cash.get(&fund).copied()
    }
    pub fn liability(&self, id: LiabilityId) -> Option<Liability> {
        self.liabilities.get(&id).copied()
    }
    pub fn economy(&self) -> &Economy {
        &self.economy
    }
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            genesis: self.genesis.clone(),
            treasury: self.treasury,
            funds: self.opening_funds.clone(),
            liabilities: self.opening_liabilities.clone(),
            history: self.history.clone(),
        }
    }
    pub fn restore(s: &Snapshot) -> Result<Self, Error> {
        if s.version != 1 || s.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut world = Self::new(
            &s.genesis,
            s.treasury,
            s.funds.clone(),
            s.liabilities.clone(),
        )
        .map_err(|_| Error::Snapshot)?;
        for &event in &s.history {
            world.apply(event).map_err(|_| Error::Snapshot)?;
        }
        if world.snapshot() != *s {
            return Err(Error::Snapshot);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{RESIDENT, SHOP};

    #[test]
    fn municipal_balances() {
        let economy = Economy::fixture();
        let fund = FundId(1);
        let liability = LiabilityId(1);
        let mut m = Municipal::new(
            &economy,
            RESIDENT,
            BTreeMap::from([(fund, 40)]),
            vec![Liability {
                id: liability,
                creditor: SHOP,
                fund: Some(fund),
                amount: 30,
            }],
        )
        .unwrap();
        let before = m.clone();
        assert_eq!(
            m.apply(Event::Pay {
                liability,
                amount: 41,
                command: CommandId(10),
                tick: 1
            }),
            Err(Error::Amount)
        );
        assert_eq!(m, before);
        m.apply(Event::Pay {
            liability,
            amount: 20,
            command: CommandId(10),
            tick: 1,
        })
        .unwrap();
        assert_eq!(m.cash(Some(fund)), Some(20));
        assert_eq!(m.cash(None), Some(60));
        assert_eq!(m.liability(liability).unwrap().amount, 10);
        assert_eq!(m.economy().cash(RESIDENT), Some(80));
        assert_eq!(m.economy().cash(SHOP), Some(70));
        assert_eq!(m.economy().total_cash(), economy.total_cash());
        assert_eq!(Municipal::restore(&m.snapshot()).unwrap(), m);
    }
}
