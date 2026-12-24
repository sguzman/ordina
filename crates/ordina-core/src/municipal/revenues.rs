//! MF02: authorized receipts and scheduled municipal obligations.
use super::{AccountId, CommandId, Error, FundId, Liability, LiabilityId, Municipal};
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AssessmentId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevenueKind {
    Tax,
    Fee,
    Grant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assessment {
    pub id: AssessmentId,
    pub kind: RevenueKind,
    pub payer: AccountId,
    pub fund: Option<FundId>,
    pub amount: u64,
    pub due: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scheduled {
    pub liability: Liability,
    pub due: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Collect {
        id: AssessmentId,
        amount: u64,
        command: CommandId,
        tick: u64,
    },
    Accrue {
        id: LiabilityId,
        tick: u64,
    },
    Pay {
        id: LiabilityId,
        amount: u64,
        command: CommandId,
        tick: u64,
    },
}
impl Event {
    fn tick(self) -> u64 {
        match self {
            Self::Collect { tick, .. } | Self::Accrue { tick, .. } | Self::Pay { tick, .. } => tick,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    opening: Municipal,
    municipal: Municipal,
    assessments: BTreeMap<AssessmentId, Assessment>,
    scheduled: BTreeMap<LiabilityId, Scheduled>,
    collected: BTreeMap<AssessmentId, u64>,
    accrued: BTreeSet<LiabilityId>,
    history: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    opening: Municipal,
    assessments: Vec<Assessment>,
    scheduled: Vec<Scheduled>,
    history: Vec<Event>,
}

impl Book {
    /// The caller supplies authorized assessments and spending limits.
    pub fn new(
        municipal: &Municipal,
        assessments: &[Assessment],
        scheduled: &[Scheduled],
    ) -> Result<Self, Error> {
        if assessments.len() > 256 || scheduled.len() > 256 {
            return Err(Error::Config);
        }
        let mut a = BTreeMap::new();
        for &item in assessments {
            if item.id.0 == 0
                || item.amount == 0
                || item.payer == municipal.treasury
                || municipal.economy().cash(item.payer).is_none()
                || municipal.cash(item.fund).is_none()
                || a.insert(item.id, item).is_some()
            {
                return Err(Error::Config);
            }
        }
        let mut s = BTreeMap::new();
        for &item in scheduled {
            let l = item.liability;
            if l.id.0 == 0
                || l.amount == 0
                || l.creditor == municipal.treasury
                || municipal.economy().cash(l.creditor).is_none()
                || municipal.cash(l.fund).is_none()
                || municipal.liability(l.id).is_some()
                || s.insert(l.id, item).is_some()
            {
                return Err(Error::Config);
            }
        }
        Ok(Self {
            opening: municipal.clone(),
            municipal: municipal.clone(),
            assessments: a,
            scheduled: s,
            collected: BTreeMap::new(),
            accrued: BTreeSet::new(),
            history: Vec::new(),
        })
    }

    pub fn apply(&mut self, event: Event) -> Result<(), Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        if self.history.last().is_some_and(|e| e.tick() > event.tick()) {
            return Err(Error::Time);
        }
        match event {
            Event::Collect {
                id,
                amount,
                command,
                tick,
            } => {
                let a = self.assessments.get(&id).ok_or(Error::Unknown)?;
                if tick < a.due {
                    return Err(Error::Time);
                }
                if amount == 0 {
                    return Err(Error::Amount);
                }
                let total = self
                    .collected
                    .get(&id)
                    .copied()
                    .unwrap_or(0)
                    .checked_add(amount)
                    .ok_or(Error::Amount)?;
                if total > a.amount {
                    return Err(Error::Amount);
                }
                self.municipal.apply(super::Event::Receive {
                    payer: a.payer,
                    fund: a.fund,
                    amount,
                    command,
                    tick,
                })?;
                self.collected.insert(id, total);
            }
            Event::Accrue { id, tick } => {
                let s = self.scheduled.get(&id).ok_or(Error::Unknown)?;
                if tick < s.due {
                    return Err(Error::Time);
                }
                if self.accrued.contains(&id) {
                    return Err(Error::Duplicate);
                }
                self.municipal.apply(super::Event::Accrue {
                    liability: s.liability,
                    tick,
                })?;
                self.accrued.insert(id);
            }
            Event::Pay {
                id,
                amount,
                command,
                tick,
            } => {
                if !self.accrued.contains(&id) {
                    return Err(Error::Unknown);
                }
                self.municipal.apply(super::Event::Pay {
                    liability: id,
                    amount,
                    command,
                    tick,
                })?;
            }
        }
        self.history.push(event);
        Ok(())
    }

    pub fn municipal(&self) -> &Municipal {
        &self.municipal
    }

    /// Uncollected amounts become overdue after the due tick.
    pub fn receivable(&self, id: AssessmentId, tick: u64) -> Option<(u64, bool)> {
        let a = self.assessments.get(&id)?;
        let remaining = a.amount - self.collected.get(&id).copied().unwrap_or(0);
        Some((remaining, remaining > 0 && tick > a.due))
    }

    pub fn obligation(&self, id: LiabilityId, tick: u64) -> Option<(u64, bool)> {
        let s = self.scheduled.get(&id)?;
        let remaining = if self.accrued.contains(&id) {
            self.municipal.liability(id)?.amount
        } else {
            s.liability.amount
        };
        Some((remaining, remaining > 0 && tick > s.due))
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            opening: self.opening.clone(),
            assessments: self.assessments.values().copied().collect(),
            scheduled: self.scheduled.values().copied().collect(),
            history: self.history.clone(),
        }
    }

    pub fn restore(s: &Snapshot) -> Result<Self, Error> {
        if s.version != 1 || s.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut book =
            Self::new(&s.opening, &s.assessments, &s.scheduled).map_err(|_| Error::Snapshot)?;
        for &event in &s.history {
            book.apply(event).map_err(|_| Error::Snapshot)?;
        }
        if book.snapshot() != *s {
            return Err(Error::Snapshot);
        }
        Ok(book)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{Economy, RESIDENT, SHOP};

    #[test]
    fn collection_and_scheduled_payment() {
        let economy = Economy::fixture();
        let fund = FundId(1);
        let m = Municipal::new(&economy, RESIDENT, BTreeMap::from([(fund, 20)]), vec![]).unwrap();
        let id = AssessmentId(1);
        let liability = LiabilityId(1);
        let mut book = Book::new(
            &m,
            &[Assessment {
                id,
                kind: RevenueKind::Tax,
                payer: SHOP,
                fund: Some(fund),
                amount: 15,
                due: 2,
            }],
            &[Scheduled {
                liability: Liability {
                    id: liability,
                    creditor: SHOP,
                    fund: Some(fund),
                    amount: 30,
                },
                due: 3,
            }],
        )
        .unwrap();
        assert_eq!(
            book.apply(Event::Collect {
                id,
                amount: 5,
                command: CommandId(1),
                tick: 1
            }),
            Err(Error::Time)
        );
        book.apply(Event::Collect {
            id,
            amount: 10,
            command: CommandId(1),
            tick: 2,
        })
        .unwrap();
        assert_eq!(book.receivable(id, 3), Some((5, true)));
        book.apply(Event::Accrue {
            id: liability,
            tick: 3,
        })
        .unwrap();
        book.apply(Event::Pay {
            id: liability,
            amount: 25,
            command: CommandId(2),
            tick: 4,
        })
        .unwrap();
        assert_eq!(book.obligation(liability, 4), Some((5, true)));
        assert_eq!(book.municipal().cash(Some(fund)), Some(5));
        assert_eq!(
            book.municipal().economy().total_cash(),
            economy.total_cash()
        );
        assert_eq!(Book::restore(&book.snapshot()).unwrap(), book);
    }
}
