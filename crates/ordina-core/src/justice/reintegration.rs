//! CJ07: voluntary encounters and private directed trust after legal discharge.
use super::process::ProceedingId;
use super::sanctions::{Custody, Ledger};
use crate::social::ResidentId;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Discharge {
        proceeding: ProceedingId,
        resident: ResidentId,
        tick: u64,
    },
    Invite {
        from: ResidentId,
        to: ResidentId,
        tick: u64,
    },
    Respond {
        from: ResidentId,
        to: ResidentId,
        accept: bool,
        tick: u64,
    },
    Contact {
        from: ResidentId,
        to: ResidentId,
        response: i8,
        tick: u64,
    },
}

impl Event {
    fn tick(self) -> u64 {
        match self {
            Self::Discharge { tick, .. }
            | Self::Invite { tick, .. }
            | Self::Respond { tick, .. }
            | Self::Contact { tick, .. } => tick,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Resident,
    Authority,
    Sequence,
    Time,
    Capacity,
    Snapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tie {
    pub trust: u8,
    pub contacts: u64,
    pub refusals: u64,
}

impl Default for Tie {
    fn default() -> Self {
        Self {
            trust: 50,
            contacts: 0,
            refusals: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reintegration {
    ledger: Ledger,
    custody: Custody,
    residents: BTreeSet<ResidentId>,
    discharged: BTreeMap<ProceedingId, ResidentId>,
    invitations: BTreeSet<(ResidentId, ResidentId)>,
    accepted: BTreeSet<(ResidentId, ResidentId)>,
    ties: BTreeMap<(ResidentId, ResidentId), Tie>,
    history: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    ledger: Ledger,
    custody: Custody,
    residents: BTreeSet<ResidentId>,
    history: Vec<Event>,
}

impl Reintegration {
    pub fn new(
        ledger: &Ledger,
        custody: &Custody,
        residents: BTreeSet<ResidentId>,
    ) -> Result<Self, Error> {
        if residents.len() > 256 {
            return Err(Error::Config);
        }
        Ok(Self {
            ledger: ledger.clone(),
            custody: custody.clone(),
            residents,
            discharged: BTreeMap::new(),
            invitations: BTreeSet::new(),
            accepted: BTreeSet::new(),
            ties: BTreeMap::new(),
            history: Vec::new(),
        })
    }

    fn pair(&self, from: ResidentId, to: ResidentId) -> Result<(), Error> {
        if from == to || !self.residents.contains(&from) || !self.residents.contains(&to) {
            return Err(Error::Resident);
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
            Event::Discharge {
                proceeding,
                resident,
                tick,
            } => {
                if !self.residents.contains(&resident) {
                    return Err(Error::Resident);
                }
                if self.discharged.contains_key(&proceeding) {
                    return Err(Error::Sequence);
                }
                if !self.ledger.settled_for(proceeding, resident, tick)
                    || self.custody.active_for(resident, tick)
                {
                    return Err(Error::Authority);
                }
                self.discharged.insert(proceeding, resident);
                // Legal status has no effect on any personal tie.
            }
            Event::Invite { from, to, .. } => {
                self.pair(from, to)?;
                if self.accepted.contains(&(from, to)) || !self.invitations.insert((from, to)) {
                    return Err(Error::Sequence);
                }
            }
            Event::Respond {
                from, to, accept, ..
            } => {
                self.pair(from, to)?;
                if !self.invitations.remove(&(to, from)) {
                    return Err(Error::Sequence);
                }
                if accept {
                    self.accepted.insert((from, to));
                } else {
                    self.ties.entry((from, to)).or_default().refusals += 1;
                }
            }
            Event::Contact {
                from, to, response, ..
            } => {
                self.pair(from, to)?;
                if !(-2..=2).contains(&response) {
                    return Err(Error::Sequence);
                }
                if !self.accepted.contains(&(from, to)) {
                    return Err(Error::Sequence);
                }
                // Both directed responses are supplied independently through contact.
                let tie = self.ties.entry((from, to)).or_default();
                tie.trust = (i16::from(tie.trust) + i16::from(response)).clamp(0, 100) as u8;
                tie.contacts += 1;
                self.accepted.remove(&(from, to));
            }
        }
        self.history.push(event);
        Ok(())
    }

    /// The caller supplies the resident whose outgoing knowledge is requested.
    pub fn personal_tie(&self, resident: ResidentId, other: ResidentId) -> Result<Tie, Error> {
        self.pair(resident, other)?;
        Ok(self
            .ties
            .get(&(resident, other))
            .copied()
            .unwrap_or_default())
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            ledger: self.ledger.clone(),
            custody: self.custody.clone(),
            residents: self.residents.clone(),
            history: self.history.clone(),
        }
    }

    pub fn restore(s: &Snapshot) -> Result<Self, Error> {
        if s.version != 1 || s.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut world =
            Self::new(&s.ledger, &s.custody, s.residents.clone()).map_err(|_| Error::Snapshot)?;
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
    use crate::justice::evidence::Evidence;
    use crate::justice::process::{Event as PE, Finding, Process};
    use crate::justice::reporting::{CaseId, Cases, Event as CE, Report, ReportId};
    use crate::justice::sanctions::{
        Account, Custody, Event as SanctionEvent, Ledger, Order, Payment,
    };
    use crate::justice::{Action, Candidate, IncidentId, Kind, Property, Register};
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, ParcelId, Topology};
    use crate::regional::Config;
    use crate::social::SocialWorld;
    fn fixture() -> (Ledger, Custody, Vec<ResidentId>) {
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
            Custody::new(&process, vec![ids[1]], 1, 5).unwrap(),
            ids,
        )
    }

    #[test]
    fn discharge_and_consent() {
        let (mut ledger, custody, ids) = fixture();
        let order = Order {
            proceeding: ProceedingId(1),
            subject: ids[0],
            fine: 10,
            victim: Some(ids[2]),
            restitution: 20,
            stated_loss: 20,
        };
        ledger
            .apply(SanctionEvent::Order {
                order,
                reviewer: ids[1],
                tick: 6,
            })
            .unwrap();
        let residents = ids.iter().copied().collect();
        let mut pending = Reintegration::new(&ledger, &custody, residents).unwrap();
        assert_eq!(
            pending.apply(Event::Discharge {
                proceeding: ProceedingId(1),
                resident: ids[0],
                tick: 6
            }),
            Err(Error::Authority)
        );
        ledger
            .apply(SanctionEvent::Pay(Payment {
                proceeding: ProceedingId(1),
                from: ids[0],
                amount: 30,
                tick: 7,
            }))
            .unwrap();
        let mut world =
            Reintegration::new(&ledger, &custody, ids.iter().copied().collect()).unwrap();
        world
            .apply(Event::Discharge {
                proceeding: ProceedingId(1),
                resident: ids[0],
                tick: 8,
            })
            .unwrap();
        assert_eq!(world.personal_tie(ids[1], ids[0]).unwrap(), Tie::default());
        assert_eq!(
            world.apply(Event::Contact {
                from: ids[1],
                to: ids[0],
                response: 2,
                tick: 9
            }),
            Err(Error::Sequence)
        );
        world
            .apply(Event::Invite {
                from: ids[0],
                to: ids[1],
                tick: 9,
            })
            .unwrap();
        world
            .apply(Event::Respond {
                from: ids[1],
                to: ids[0],
                accept: false,
                tick: 10,
            })
            .unwrap();
        assert_eq!(world.personal_tie(ids[1], ids[0]).unwrap().refusals, 1);
        world
            .apply(Event::Invite {
                from: ids[0],
                to: ids[1],
                tick: 11,
            })
            .unwrap();
        world
            .apply(Event::Respond {
                from: ids[1],
                to: ids[0],
                accept: true,
                tick: 12,
            })
            .unwrap();
        world
            .apply(Event::Contact {
                from: ids[1],
                to: ids[0],
                response: 2,
                tick: 13,
            })
            .unwrap();
        assert_eq!(world.personal_tie(ids[1], ids[0]).unwrap().trust, 52);
        assert_eq!(world.personal_tie(ids[0], ids[1]).unwrap().trust, 50);
        assert_eq!(Reintegration::restore(&world.snapshot()).unwrap(), world);
    }
}
