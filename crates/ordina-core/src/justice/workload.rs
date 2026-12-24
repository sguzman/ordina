//! CJ04: bounded administrative review of voluntarily submitted reports.
use super::reporting::{CaseId, Cases, ReportId, Status};
use crate::social::ResidentId;
use std::collections::BTreeMap;

const LIMIT: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reviewer {
    pub id: ResidentId,
    pub minutes_per_period: u32,
    pub qualified: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub case: CaseId,
    pub report: ReportId,
    /// Supplied administrative work and travel costs, in minutes.
    pub work: u32,
    pub travel: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    MissingStatement,
    ReadyForIndependentReview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    pub task: u64,
    pub reviewer: ResidentId,
    pub period: u64,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Queue(Task),
    Review {
        task: u64,
        reviewer: ResidentId,
        period: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Task,
    Access,
    Qualification,
    Capacity,
    Time,
    Duplicate,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workload {
    cases: Cases,
    reviewers: BTreeMap<ResidentId, Reviewer>,
    tasks: BTreeMap<u64, Task>,
    completed: BTreeMap<u64, Completion>,
    spent: BTreeMap<(u64, ResidentId), u32>,
    history: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    cases: Cases,
    reviewers: BTreeMap<ResidentId, Reviewer>,
    history: Vec<Event>,
}

impl Workload {
    /// Reviewers must already have access to the supplied case register.
    pub fn new(cases: &Cases, reviewers: &[Reviewer]) -> Result<Self, Error> {
        if reviewers.len() > 256 {
            return Err(Error::Config);
        }
        let mut map = BTreeMap::new();
        for &r in reviewers {
            if r.minutes_per_period == 0
                || cases.case(r.id, CaseId(0)).is_err()
                || map.insert(r.id, r).is_some()
            {
                return Err(Error::Config);
            }
        }
        Ok(Self {
            cases: cases.clone(),
            reviewers: map,
            tasks: BTreeMap::new(),
            completed: BTreeMap::new(),
            spent: BTreeMap::new(),
            history: Vec::new(),
        })
    }

    pub fn apply(&mut self, event: Event) -> Result<(), Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        match event {
            Event::Queue(task) => {
                if task.id == 0 || task.work == 0 || task.work.checked_add(task.travel).is_none() {
                    return Err(Error::Task);
                }
                if self.tasks.contains_key(&task.id) {
                    return Err(Error::Duplicate);
                }
                let reviewer = self.reviewers.keys().next().ok_or(Error::Access)?;
                let case = self
                    .cases
                    .case(*reviewer, task.case)
                    .map_err(|_| Error::Access)?
                    .ok_or(Error::Task)?;
                if case.status != Status::Open || !case.reports.contains(&task.report) {
                    return Err(Error::Task);
                }
                if self
                    .tasks
                    .values()
                    .any(|t| t.case == task.case && t.report == task.report)
                {
                    return Err(Error::Duplicate);
                }
                self.tasks.insert(task.id, task);
            }
            Event::Review {
                task,
                reviewer,
                period,
            } => {
                let r = self.reviewers.get(&reviewer).ok_or(Error::Access)?;
                if !r.qualified {
                    return Err(Error::Qualification);
                }
                if self
                    .history
                    .iter()
                    .any(|e| matches!(e, Event::Review { period: p, .. } if *p > period))
                {
                    return Err(Error::Time);
                }
                let t = self.tasks.get(&task).ok_or(Error::Task)?;
                if self.completed.contains_key(&task) {
                    return Err(Error::Duplicate);
                }
                let case = self
                    .cases
                    .case(reviewer, t.case)
                    .map_err(|_| Error::Access)?
                    .ok_or(Error::Task)?;
                if case.status != Status::Open {
                    return Err(Error::Task);
                }
                let cost = t.work.checked_add(t.travel).ok_or(Error::Capacity)?;
                let used = self.spent.get(&(period, reviewer)).copied().unwrap_or(0);
                let total = used.checked_add(cost).ok_or(Error::Capacity)?;
                if total > r.minutes_per_period {
                    return Err(Error::Capacity);
                }
                let statement = self
                    .cases
                    .report_evidence(reviewer, t.report)
                    .map_err(|_| Error::Access)?;
                let outcome = if statement.is_some() {
                    Outcome::ReadyForIndependentReview
                } else {
                    Outcome::MissingStatement
                };
                self.spent.insert((period, reviewer), total);
                self.completed.insert(
                    task,
                    Completion {
                        task,
                        reviewer,
                        period,
                        outcome,
                    },
                );
            }
        }
        self.history.push(event);
        Ok(())
    }

    pub fn pending(&self) -> usize {
        self.tasks.len() - self.completed.len()
    }
    pub fn completion(&self, task: u64) -> Option<Completion> {
        self.completed.get(&task).copied()
    }
    pub fn minutes_used(&self, period: u64, reviewer: ResidentId) -> u32 {
        self.spent.get(&(period, reviewer)).copied().unwrap_or(0)
    }
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            cases: self.cases.clone(),
            reviewers: self.reviewers.clone(),
            history: self.history.clone(),
        }
    }
    pub fn restore(s: &Snapshot) -> Result<Self, Error> {
        if s.version != 1 || s.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let reviewers: Vec<_> = s.reviewers.values().copied().collect();
        let mut world = Self::new(&s.cases, &reviewers).map_err(|_| Error::Snapshot)?;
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
    use crate::justice::evidence::{
        Basis, Claim, Event as EvidenceEvent, Evidence, Observation, ObservationId, Statement,
        StatementId, Uncertainty,
    };
    use crate::justice::reporting::{Event as CaseEvent, Report};
    use crate::justice::{Action, Candidate, IncidentId, Kind, Property, Register};
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, ParcelId, Topology};
    use crate::regional::Config;
    use crate::social::SocialWorld;
    use std::collections::BTreeSet;

    fn fixture() -> (Workload, Vec<ResidentId>) {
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
                tick: 10,
                resident: ids[0],
                property: Property::Parcel(ParcelId(1)),
                kind: Kind::Damage,
                action: Action::Alter,
            })
            .unwrap();
        let mut evidence = Evidence::new(&register, BTreeSet::new()).unwrap();
        evidence
            .apply(EvidenceEvent::Observe(Observation {
                id: ObservationId(1),
                incident: IncidentId(1),
                witness: ids[1],
                tick: 10,
                claim: Claim::Occurrence,
                uncertainty: Uncertainty::High,
            }))
            .unwrap();
        evidence
            .apply(EvidenceEvent::State(Statement {
                id: StatementId(1),
                incident: IncidentId(1),
                speaker: ids[1],
                tick: 11,
                claim: Claim::Occurrence,
                uncertainty: Uncertainty::High,
                basis: Basis::Personal(ObservationId(1)),
            }))
            .unwrap();
        let mut cases = Cases::new(
            &evidence,
            &register,
            ids.iter().copied().collect(),
            BTreeSet::from([ids[0], ids[2]]),
        )
        .unwrap();
        for (n, reporter, statement) in [(1, ids[1], Some(StatementId(1))), (2, ids[0], None)] {
            cases
                .apply(CaseEvent::Report {
                    report: Report {
                        id: ReportId(n),
                        incident: IncidentId(1),
                        reporter,
                        tick: 12,
                        statement,
                    },
                    case: CaseId(1),
                })
                .unwrap();
        }
        let world = Workload::new(
            &cases,
            &[
                Reviewer {
                    id: ids[2],
                    minutes_per_period: 60,
                    qualified: true,
                },
                Reviewer {
                    id: ids[0],
                    minutes_per_period: 60,
                    qualified: false,
                },
            ],
        )
        .unwrap();
        (world, ids)
    }

    #[test]
    fn access_and_capacity() {
        let (mut world, ids) = fixture();
        world
            .apply(Event::Queue(Task {
                id: 1,
                case: CaseId(1),
                report: ReportId(1),
                work: 40,
                travel: 10,
            }))
            .unwrap();
        world
            .apply(Event::Queue(Task {
                id: 2,
                case: CaseId(1),
                report: ReportId(2),
                work: 20,
                travel: 5,
            }))
            .unwrap();
        let before = world.clone();
        assert_eq!(
            world.apply(Event::Review {
                task: 1,
                reviewer: ids[0],
                period: 1
            }),
            Err(Error::Qualification)
        );
        assert_eq!(world, before);
        world
            .apply(Event::Review {
                task: 1,
                reviewer: ids[2],
                period: 1,
            })
            .unwrap();
        assert_eq!(
            world.apply(Event::Review {
                task: 2,
                reviewer: ids[2],
                period: 1
            }),
            Err(Error::Capacity)
        );
        assert_eq!(world.pending(), 1);
        world
            .apply(Event::Review {
                task: 2,
                reviewer: ids[2],
                period: 2,
            })
            .unwrap();
        assert_eq!(
            world.completion(2).unwrap().outcome,
            Outcome::MissingStatement
        );
        assert_eq!(Workload::restore(&world.snapshot()).unwrap(), world);
    }

    #[test]
    fn matched_workload() {
        for work in [10, 30, 50] {
            for travel in [0, 10] {
                for report in [1, 2] {
                    let (mut world, ids) = fixture();
                    world
                        .apply(Event::Queue(Task {
                            id: 1,
                            case: CaseId(1),
                            report: ReportId(report),
                            work,
                            travel,
                        }))
                        .unwrap();
                    world
                        .apply(Event::Review {
                            task: 1,
                            reviewer: ids[2],
                            period: 1,
                        })
                        .unwrap();
                    let outcome = world.completion(1).unwrap().outcome;
                    assert_eq!(
                        outcome,
                        if report == 1 {
                            Outcome::ReadyForIndependentReview
                        } else {
                            Outcome::MissingStatement
                        }
                    );
                    assert_eq!(world.minutes_used(1, ids[2]), work + travel);
                    assert_eq!(Workload::restore(&world.snapshot()).unwrap(), world);
                    println!("CJ04_ROW work={work} travel={travel} report={report} outcome={outcome:?} replay_equal=true");
                }
            }
        }
    }
}
