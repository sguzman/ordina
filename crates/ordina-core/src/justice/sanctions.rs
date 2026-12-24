//! CJ06: bounded monetary orders and balanced restitution transfers.
use super::process::{Finding, ProceedingId, Process};
use crate::social::ResidentId;
use std::collections::BTreeMap;
const LIMIT: usize = 2048;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Account {
    Resident(ResidentId),
    Treasury,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub proceeding: ProceedingId,
    pub subject: ResidentId,
    pub fine: u64,
    pub victim: Option<ResidentId>,
    pub restitution: u64,
    pub stated_loss: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Payment {
    pub proceeding: ProceedingId,
    pub from: ResidentId,
    pub amount: u64,
    pub tick: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Order {
        order: Order,
        reviewer: ResidentId,
        tick: u64,
    },
    Pay(Payment),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Authority,
    Finding,
    Limit,
    Funds,
    Order,
    Duplicate,
    Time,
    Capacity,
    Snapshot,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    process: Process,
    reviewers: Vec<ResidentId>,
    max_fine: u64,
    opening: BTreeMap<Account, u64>,
    balances: BTreeMap<Account, u64>,
    orders: BTreeMap<ProceedingId, Order>,
    paid: BTreeMap<ProceedingId, u64>,
    history: Vec<Event>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    process: Process,
    reviewers: Vec<ResidentId>,
    max_fine: u64,
    opening: BTreeMap<Account, u64>,
    history: Vec<Event>,
}
impl Ledger {
    pub fn new(
        process: &Process,
        reviewers: Vec<ResidentId>,
        max_fine: u64,
        balances: BTreeMap<Account, u64>,
    ) -> Result<Self, Error> {
        if reviewers.is_empty()
            || reviewers.len() > 256
            || max_fine == 0
            || balances.len() > 512
            || !balances.contains_key(&Account::Treasury)
        {
            return Err(Error::Config);
        }
        Ok(Self {
            process: process.clone(),
            reviewers,
            max_fine,
            opening: balances.clone(),
            balances,
            orders: BTreeMap::new(),
            paid: BTreeMap::new(),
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
            Event::Order {
                order, reviewer, ..
            } => {
                if !self.reviewers.contains(&reviewer) {
                    return Err(Error::Authority);
                }
                if self.orders.contains_key(&order.proceeding) {
                    return Err(Error::Duplicate);
                }
                let p = self
                    .process
                    .get(reviewer, order.proceeding)
                    .map_err(|_| Error::Authority)?
                    .ok_or(Error::Order)?;
                if p.finding != Finding::Supported || p.subject != order.subject {
                    return Err(Error::Finding);
                }
                if order.fine > self.max_fine
                    || order.fine.checked_add(order.restitution).is_none()
                    || order.restitution > order.stated_loss
                    || order.restitution > 0 && order.victim.is_none()
                    || order.victim == Some(order.subject)
                {
                    return Err(Error::Limit);
                }
                if !self
                    .balances
                    .contains_key(&Account::Resident(order.subject))
                    || order
                        .victim
                        .is_some_and(|v| !self.balances.contains_key(&Account::Resident(v)))
                {
                    return Err(Error::Config);
                }
                self.orders.insert(order.proceeding, order);
            }
            Event::Pay(p) => {
                let o = self.orders.get(&p.proceeding).ok_or(Error::Order)?;
                if p.from != o.subject || p.amount == 0 {
                    return Err(Error::Order);
                }
                let done = self.paid.get(&p.proceeding).copied().unwrap_or(0);
                let due = o.fine.checked_add(o.restitution).ok_or(Error::Limit)?;
                let next = done.checked_add(p.amount).ok_or(Error::Limit)?;
                if next > due {
                    return Err(Error::Limit);
                }
                let balance = self
                    .balances
                    .get(&Account::Resident(p.from))
                    .copied()
                    .ok_or(Error::Funds)?;
                if balance < p.amount {
                    return Err(Error::Funds);
                }
                let fine_left = o.fine.saturating_sub(done);
                let fine_paid = p.amount.min(fine_left);
                let rest_paid = p.amount - fine_paid;
                let mut updated = self.balances.clone();
                updated.insert(Account::Resident(p.from), balance - p.amount);
                let treasury = updated
                    .get(&Account::Treasury)
                    .copied()
                    .ok_or(Error::Config)?;
                updated.insert(
                    Account::Treasury,
                    treasury.checked_add(fine_paid).ok_or(Error::Limit)?,
                );
                if rest_paid > 0 {
                    let v = o.victim.ok_or(Error::Order)?;
                    if v == p.from {
                        return Err(Error::Order);
                    }
                    let b = updated
                        .get(&Account::Resident(v))
                        .copied()
                        .ok_or(Error::Config)?;
                    updated.insert(
                        Account::Resident(v),
                        b.checked_add(rest_paid).ok_or(Error::Limit)?,
                    );
                }
                self.balances = updated;
                self.paid.insert(p.proceeding, next);
            }
        }
        self.history.push(event);
        Ok(())
    }
    pub fn settled_for(&self, id: ProceedingId, resident: ResidentId, tick: u64) -> bool {
        if self.history.last().is_some_and(|e| e.tick() > tick) {
            return false;
        }
        self.orders.get(&id).is_some_and(|o| {
            o.subject == resident && o.fine.checked_add(o.restitution) == Some(self.paid(id))
        })
    }

    pub fn balance(&self, a: Account) -> u64 {
        self.balances.get(&a).copied().unwrap_or(0)
    }
    pub fn paid(&self, id: ProceedingId) -> u64 {
        self.paid.get(&id).copied().unwrap_or(0)
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            process: self.process.clone(),
            reviewers: self.reviewers.clone(),
            max_fine: self.max_fine,
            opening: self.opening.clone(),
            history: self.history.clone(),
        }
    }
    pub fn restore(s: &Snapshot) -> Result<Self, Error> {
        if s.version != 1 || s.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut x = Self::new(
            &s.process,
            s.reviewers.clone(),
            s.max_fine,
            s.opening.clone(),
        )
        .map_err(|_| Error::Snapshot)?;
        for &e in &s.history {
            x.apply(e).map_err(|_| Error::Snapshot)?
        }
        if x.snapshot() != *s {
            return Err(Error::Snapshot);
        }
        Ok(x)
    }
}
impl Event {
    fn tick(self) -> u64 {
        match self {
            Self::Order { tick, .. } => tick,
            Self::Pay(p) => p.tick,
        }
    }
}

/// Simulated, time limited custody allocation. The clock advances explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub proceeding: ProceedingId,
    pub subject: ResidentId,
    pub until: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Custody {
    process: Process,
    reviewers: Vec<ResidentId>,
    capacity: usize,
    max_duration: u64,
    tick: u64,
    placements: BTreeMap<ResidentId, Placement>,
    history: Vec<CustodyEvent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyEvent {
    Place {
        proceeding: ProceedingId,
        reviewer: ResidentId,
        tick: u64,
        duration: u64,
    },
    Advance {
        tick: u64,
    },
}

impl Custody {
    pub fn new(
        process: &Process,
        reviewers: Vec<ResidentId>,
        capacity: usize,
        max_duration: u64,
    ) -> Result<Self, Error> {
        if reviewers.is_empty()
            || reviewers.len() > 256
            || capacity == 0
            || capacity > 256
            || max_duration == 0
        {
            return Err(Error::Config);
        }
        Ok(Self {
            process: process.clone(),
            reviewers,
            capacity,
            max_duration,
            tick: 0,
            placements: BTreeMap::new(),
            history: Vec::new(),
        })
    }

    pub fn apply(&mut self, event: CustodyEvent) -> Result<(), Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        let tick = match event {
            CustodyEvent::Place { tick, .. } | CustodyEvent::Advance { tick } => tick,
        };
        if tick < self.tick {
            return Err(Error::Time);
        }
        if let CustodyEvent::Place {
            proceeding,
            reviewer,
            duration,
            ..
        } = event
        {
            if !self.reviewers.contains(&reviewer) {
                return Err(Error::Authority);
            }
            let p = self
                .process
                .get(reviewer, proceeding)
                .map_err(|_| Error::Authority)?
                .ok_or(Error::Order)?;
            if p.finding != Finding::Supported {
                return Err(Error::Finding);
            }
            if self.history.iter().any(|e| matches!(e, CustodyEvent::Place { proceeding: prior, .. } if *prior == proceeding)) { return Err(Error::Duplicate); }
            if duration == 0 || duration > self.max_duration {
                return Err(Error::Limit);
            }
            let until = tick.checked_add(duration).ok_or(Error::Limit)?;
            let active = self.placements.values().filter(|p| p.until > tick).count();
            if self
                .placements
                .get(&p.subject)
                .is_some_and(|p| p.until > tick)
            {
                return Err(Error::Duplicate);
            }
            if active >= self.capacity {
                return Err(Error::Capacity);
            }
            let subject = p.subject;
            self.placements.retain(|_, p| p.until > tick);
            self.placements.insert(
                subject,
                Placement {
                    proceeding,
                    subject,
                    until,
                },
            );
        } else {
            self.placements.retain(|_, p| p.until > tick);
        }
        self.tick = tick;
        self.history.push(event);
        Ok(())
    }

    pub fn active_for(&self, resident: ResidentId, tick: u64) -> bool {
        tick < self.tick
            || self
                .placements
                .get(&resident)
                .is_some_and(|p| p.until > tick)
    }

    pub fn occupied(&self) -> usize {
        self.placements.len()
    }

    pub fn replay(&self) -> Result<Self, Error> {
        let mut result = Self::new(
            &self.process,
            self.reviewers.clone(),
            self.capacity,
            self.max_duration,
        )?;
        for &event in &self.history {
            result.apply(event).map_err(|_| Error::Snapshot)?;
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::justice::evidence::Evidence;
    use crate::justice::process::{Event as PE, Process};
    use crate::justice::reporting::{CaseId, Cases, Event as CE, Report, ReportId};
    use crate::justice::{Action, Candidate, IncidentId, Kind, Property, Register};
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, ParcelId, Topology};
    use crate::regional::Config;
    use crate::social::SocialWorld;
    use std::collections::BTreeSet;

    fn fixture() -> (Ledger, Vec<ResidentId>) {
        let land = LandRegister::fixture();
        let buildings = BuildingRegister::fixture(&Topology::fixture(), &land);
        let residents = SocialWorld::new(Config::default(), 0)
            .unwrap()
            .residents()
            .to_vec();
        let ids: Vec<_> = residents.iter().map(|r| r.id).collect();
        let mut register = Register::new(&land, &buildings, &residents, &[], &[]).unwrap();
        register
            .record(Candidate {
                id: IncidentId(1),
                tick: 1,
                resident: ids[0],
                property: Property::Parcel(ParcelId(1)),
                kind: Kind::Damage,
                action: Action::Alter,
            })
            .unwrap();
        let evidence = Evidence::new(&register, BTreeSet::new()).unwrap();
        let mut cases = Cases::new(
            &evidence,
            &register,
            ids.iter().copied().collect(),
            BTreeSet::from([ids[1], ids[2]]),
        )
        .unwrap();
        cases
            .apply(CE::Report {
                report: Report {
                    id: ReportId(1),
                    incident: IncidentId(1),
                    reporter: ids[0],
                    tick: 2,
                    statement: None,
                },
                case: CaseId(1),
            })
            .unwrap();
        let mut process = Process::new(
            &cases,
            BTreeSet::from([ids[0]]),
            BTreeSet::from([ids[1], ids[2]]),
        )
        .unwrap();
        process
            .apply(PE::Open {
                id: ProceedingId(1),
                case: CaseId(1),
                subject: ids[0],
                reviewer: ids[1],
                tick: 3,
                deadline: 10,
            })
            .unwrap();
        process
            .apply(PE::Notice {
                id: ProceedingId(1),
                tick: 4,
            })
            .unwrap();
        process
            .apply(PE::Decide {
                id: ProceedingId(1),
                reviewer: ids[1],
                tick: 5,
                finding: Finding::Supported,
                reason: 1,
                evidence_count: 1,
            })
            .unwrap();
        let balances = BTreeMap::from([
            (Account::Treasury, 0),
            (Account::Resident(ids[0]), 100),
            (Account::Resident(ids[2]), 0),
        ]);
        (
            Ledger::new(&process, vec![ids[1]], 20, balances).unwrap(),
            ids,
        )
    }

    #[test]
    fn timed_capacity_and_release() {
        let (ledger, ids) = fixture();
        let mut custody = Custody::new(&ledger.process, vec![ids[1]], 1, 5).unwrap();
        let place = CustodyEvent::Place {
            proceeding: ProceedingId(1),
            reviewer: ids[1],
            tick: 6,
            duration: 3,
        };
        custody.apply(place).unwrap();
        assert_eq!(custody.occupied(), 1);
        custody.apply(CustodyEvent::Advance { tick: 9 }).unwrap();
        assert_eq!(custody.occupied(), 0);
        assert_eq!(
            custody.apply(CustodyEvent::Place {
                proceeding: ProceedingId(1),
                reviewer: ids[1],
                tick: 10,
                duration: 1
            }),
            Err(Error::Duplicate)
        );
        assert_eq!(custody.replay().unwrap(), custody);
    }

    #[test]
    fn balanced_partial_payments() {
        let (mut ledger, ids) = fixture();
        let order = Order {
            proceeding: ProceedingId(1),
            subject: ids[0],
            fine: 10,
            victim: Some(ids[2]),
            restitution: 30,
            stated_loss: 40,
        };
        assert_eq!(
            ledger.apply(Event::Order {
                order: Order {
                    victim: Some(ids[0]),
                    ..order
                },
                reviewer: ids[1],
                tick: 6
            }),
            Err(Error::Limit)
        );
        ledger
            .apply(Event::Order {
                order,
                reviewer: ids[1],
                tick: 6,
            })
            .unwrap();
        for amount in [7, 13, 20] {
            ledger
                .apply(Event::Pay(Payment {
                    proceeding: order.proceeding,
                    from: ids[0],
                    amount,
                    tick: 7,
                }))
                .unwrap();
        }
        assert_eq!(ledger.balance(Account::Resident(ids[0])), 60);
        assert_eq!(ledger.balance(Account::Resident(ids[2])), 30);
        assert_eq!(ledger.balance(Account::Treasury), 10);
        let before = ledger.clone();
        assert_eq!(
            ledger.apply(Event::Pay(Payment {
                proceeding: order.proceeding,
                from: ids[0],
                amount: 1,
                tick: 8
            })),
            Err(Error::Limit)
        );
        assert_eq!(ledger, before);
        assert_eq!(Ledger::restore(&ledger.snapshot()).unwrap(), ledger);
    }
}
