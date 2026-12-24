//! CJ05: notices, reasoned determinations and appeals.
use super::reporting::{CaseId, Cases};
use crate::social::ResidentId;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProceedingId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finding {
    Unresolved,
    Supported,
    Unsupported,
    Reversed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Open {
        id: ProceedingId,
        case: CaseId,
        subject: ResidentId,
        reviewer: ResidentId,
        tick: u64,
        deadline: u64,
    },
    Notice {
        id: ProceedingId,
        tick: u64,
    },
    Decide {
        id: ProceedingId,
        reviewer: ResidentId,
        tick: u64,
        finding: Finding,
        reason: u16,
        evidence_count: u16,
    },
    Appeal {
        id: ProceedingId,
        subject: ResidentId,
        tick: u64,
        reason: u16,
    },
    AppealDecision {
        id: ProceedingId,
        reviewer: ResidentId,
        tick: u64,
        reverse: bool,
        reason: u16,
    },
}
impl Event {
    fn tick(self) -> u64 {
        match self {
            Self::Open { tick, .. }
            | Self::Notice { tick, .. }
            | Self::Decide { tick, .. }
            | Self::Appeal { tick, .. }
            | Self::AppealDecision { tick, .. } => tick,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Access,
    Case,
    Authority,
    Sequence,
    Time,
    Reason,
    Evidence,
    Duplicate,
    Capacity,
    Snapshot,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proceeding {
    pub id: ProceedingId,
    pub case: CaseId,
    pub subject: ResidentId,
    pub reviewer: ResidentId,
    pub opened: u64,
    pub deadline: u64,
    pub finding: Finding,
    pub appealed: bool,
    pub history: Vec<Event>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    cases: Cases,
    subjects: BTreeSet<ResidentId>,
    reviewers: BTreeSet<ResidentId>,
    records: BTreeMap<ProceedingId, Proceeding>,
    history: Vec<Event>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    cases: Cases,
    subjects: BTreeSet<ResidentId>,
    reviewers: BTreeSet<ResidentId>,
    history: Vec<Event>,
}
impl Process {
    pub fn new(
        cases: &Cases,
        subjects: BTreeSet<ResidentId>,
        reviewers: BTreeSet<ResidentId>,
    ) -> Result<Self, Error> {
        if subjects.len() > 256 || reviewers.len() > 256 || reviewers.is_empty() {
            return Err(Error::Config);
        }
        Ok(Self {
            cases: cases.clone(),
            subjects,
            reviewers,
            records: BTreeMap::new(),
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
            Event::Open {
                id,
                case,
                subject,
                reviewer,
                tick,
                deadline,
            } => {
                if id.0 == 0 || self.records.contains_key(&id) {
                    return Err(Error::Duplicate);
                }
                if !self.subjects.contains(&subject) || !self.reviewers.contains(&reviewer) {
                    return Err(Error::Authority);
                }
                if deadline <= tick {
                    return Err(Error::Time);
                }
                if self
                    .cases
                    .case(reviewer, case)
                    .map_err(|_| Error::Access)?
                    .is_none()
                {
                    return Err(Error::Case);
                }
                self.records.insert(
                    id,
                    Proceeding {
                        id,
                        case,
                        subject,
                        reviewer,
                        opened: tick,
                        deadline,
                        finding: Finding::Unresolved,
                        appealed: false,
                        history: vec![event],
                    },
                );
            }
            Event::Notice { id, tick } => {
                let p = self.records.get_mut(&id).ok_or(Error::Case)?;
                if !matches!(p.history.last(), Some(Event::Open { .. })) || tick > p.deadline {
                    return Err(Error::Sequence);
                }
                p.history.push(event);
            }
            Event::Decide {
                id,
                reviewer,
                tick,
                finding,
                reason,
                evidence_count,
            } => {
                let p = self.records.get_mut(&id).ok_or(Error::Case)?;
                if reviewer != p.reviewer || !self.reviewers.contains(&reviewer) {
                    return Err(Error::Authority);
                }
                if !matches!(p.history.last(), Some(Event::Notice { .. })) || tick > p.deadline {
                    return Err(Error::Sequence);
                }
                if reason == 0 {
                    return Err(Error::Reason);
                }
                if finding == Finding::Supported && evidence_count == 0 {
                    return Err(Error::Evidence);
                }
                if finding == Finding::Unresolved {
                    return Err(Error::Sequence);
                }
                p.finding = finding;
                p.history.push(event);
            }
            Event::Appeal {
                id,
                subject,
                tick,
                reason,
            } => {
                let p = self.records.get_mut(&id).ok_or(Error::Case)?;
                if subject != p.subject || p.appealed {
                    return Err(Error::Authority);
                }
                if !matches!(p.finding, Finding::Supported | Finding::Unsupported)
                    || tick > p.deadline
                {
                    return Err(Error::Sequence);
                }
                if reason == 0 {
                    return Err(Error::Reason);
                }
                p.appealed = true;
                p.history.push(event);
            }
            Event::AppealDecision {
                id,
                reviewer,
                tick,
                reverse,
                reason,
            } => {
                let p = self.records.get_mut(&id).ok_or(Error::Case)?;
                if reviewer == p.reviewer || !self.reviewers.contains(&reviewer) {
                    return Err(Error::Authority);
                }
                if !p.appealed
                    || !matches!(p.history.last(), Some(Event::Appeal { .. }))
                    || tick > p.deadline
                {
                    return Err(Error::Sequence);
                }
                if reason == 0 {
                    return Err(Error::Reason);
                }
                if reverse {
                    p.finding = Finding::Reversed
                }
                p.history.push(event);
            }
        }
        self.history.push(event);
        Ok(())
    }
    pub fn get(
        &self,
        reviewer: ResidentId,
        id: ProceedingId,
    ) -> Result<Option<&Proceeding>, Error> {
        if !self.reviewers.contains(&reviewer) {
            return Err(Error::Access);
        }
        Ok(self.records.get(&id))
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            cases: self.cases.clone(),
            subjects: self.subjects.clone(),
            reviewers: self.reviewers.clone(),
            history: self.history.clone(),
        }
    }
    pub fn restore(s: &Snapshot) -> Result<Self, Error> {
        if s.version != 1 || s.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut p = Self::new(&s.cases, s.subjects.clone(), s.reviewers.clone())
            .map_err(|_| Error::Snapshot)?;
        for &e in &s.history {
            p.apply(e).map_err(|_| Error::Snapshot)?
        }
        if p.snapshot() != *s {
            return Err(Error::Snapshot);
        }
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::justice::evidence::Evidence;
    use crate::justice::reporting::{Cases, Event as CE, Report, ReportId};
    use crate::justice::{Action, Candidate, IncidentId, Kind, Property, Register};
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, ParcelId, Topology};
    use crate::regional::Config;
    use crate::social::SocialWorld;
    #[test]
    fn process_and_replay() {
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
        let mut p = Process::new(
            &cases,
            BTreeSet::from([ids[0]]),
            BTreeSet::from([ids[1], ids[2]]),
        )
        .unwrap();
        p.apply(Event::Open {
            id: ProceedingId(1),
            case: CaseId(1),
            subject: ids[0],
            reviewer: ids[1],
            tick: 3,
            deadline: 10,
        })
        .unwrap();
        p.apply(Event::Notice {
            id: ProceedingId(1),
            tick: 4,
        })
        .unwrap();
        assert_eq!(
            p.apply(Event::Decide {
                id: ProceedingId(1),
                reviewer: ids[1],
                tick: 5,
                finding: Finding::Supported,
                reason: 1,
                evidence_count: 0
            }),
            Err(Error::Evidence)
        );
        p.apply(Event::Decide {
            id: ProceedingId(1),
            reviewer: ids[1],
            tick: 5,
            finding: Finding::Unsupported,
            reason: 2,
            evidence_count: 0,
        })
        .unwrap();
        p.apply(Event::Appeal {
            id: ProceedingId(1),
            subject: ids[0],
            tick: 6,
            reason: 3,
        })
        .unwrap();
        p.apply(Event::AppealDecision {
            id: ProceedingId(1),
            reviewer: ids[2],
            tick: 7,
            reverse: true,
            reason: 4,
        })
        .unwrap();
        assert_eq!(
            p.get(ids[1], ProceedingId(1)).unwrap().unwrap().finding,
            Finding::Reversed
        );
        assert_eq!(Process::restore(&p.snapshot()).unwrap(), p);
    }
}
