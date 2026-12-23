//! CJ03: voluntary reports and persistent administrative cases.
use super::evidence::{Evidence, Statement, StatementId};
use super::IncidentId;
use crate::social::ResidentId;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReportId(pub u64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CaseId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub id: ReportId,
    pub incident: IncidentId,
    pub reporter: ResidentId,
    pub tick: u64,
    pub statement: Option<StatementId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub id: CaseId,
    pub incident: IncidentId,
    pub opened: u64,
    pub status: Status,
    pub reports: Vec<ReportId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Report {
        report: Report,
        case: CaseId,
    },
    Close {
        case: CaseId,
        reviewer: ResidentId,
        tick: u64,
    },
    Reopen {
        case: CaseId,
        reviewer: ResidentId,
        tick: u64,
    },
}

impl Event {
    fn tick(self) -> u64 {
        match self {
            Self::Report { report, .. } => report.tick,
            Self::Close { tick, .. } | Self::Reopen { tick, .. } => tick,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Incident,
    Resident,
    Source,
    Duplicate,
    Case,
    Authority,
    Time,
    Capacity,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cases {
    evidence: Evidence,
    incidents: BTreeMap<IncidentId, u64>,
    residents: BTreeSet<ResidentId>,
    reviewers: BTreeSet<ResidentId>,
    reports: BTreeMap<ReportId, Report>,
    cases: BTreeMap<CaseId, Case>,
    by_incident: BTreeMap<IncidentId, CaseId>,
    history: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    evidence: Evidence,
    incidents: BTreeMap<IncidentId, u64>,
    residents: BTreeSet<ResidentId>,
    reviewers: BTreeSet<ResidentId>,
    history: Vec<Event>,
}

impl Cases {
    /// The simulation supplies the validated register and eligible residents.
    /// No case is opened until a voluntary report is supplied.
    pub fn new(
        evidence: &Evidence,
        register: &super::Register,
        residents: BTreeSet<ResidentId>,
        reviewers: BTreeSet<ResidentId>,
    ) -> Result<Self, Error> {
        if evidence.register() != register
            || residents.len() > 256
            || reviewers.len() > 256
            || residents.iter().any(|&r| !register.has_resident(r))
            || !reviewers.is_subset(&residents)
        {
            return Err(Error::Config);
        }
        let incidents = register
            .records()
            .iter()
            .map(|(&id, r)| (id, r.candidate.tick))
            .collect();
        Ok(Self {
            evidence: evidence.clone(),
            incidents,
            residents,
            reviewers,
            reports: BTreeMap::new(),
            cases: BTreeMap::new(),
            by_incident: BTreeMap::new(),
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
            Event::Report { report: r, case } => {
                let &incident_tick = self.incidents.get(&r.incident).ok_or(Error::Incident)?;
                if !self.residents.contains(&r.reporter) {
                    return Err(Error::Resident);
                }
                if r.tick < incident_tick {
                    return Err(Error::Time);
                }
                if r.id.0 == 0 || self.reports.contains_key(&r.id) {
                    return Err(Error::Duplicate);
                }
                if case.0 == 0 {
                    return Err(Error::Case);
                }
                if let Some(existing) = self.by_incident.get(&r.incident) {
                    if *existing != case {
                        return Err(Error::Case);
                    }
                } else if self.cases.contains_key(&case) {
                    return Err(Error::Case);
                }
                if let Some(id) = r.statement {
                    let (_, statements) = self.evidence.personal(r.reporter);
                    let s = statements
                        .iter()
                        .find(|s| s.id == id)
                        .ok_or(Error::Source)?;
                    if s.incident != r.incident || s.tick > r.tick {
                        return Err(Error::Source);
                    }
                }
                self.cases
                    .entry(case)
                    .or_insert_with(|| Case {
                        id: case,
                        incident: r.incident,
                        opened: r.tick,
                        status: Status::Open,
                        reports: Vec::new(),
                    })
                    .reports
                    .push(r.id);
                self.by_incident.insert(r.incident, case);
                self.reports.insert(r.id, r);
                // Additional reports remain attached to closed cases until explicitly reopened.
            }
            Event::Close { case, reviewer, .. } | Event::Reopen { case, reviewer, .. } => {
                if !self.reviewers.contains(&reviewer) {
                    return Err(Error::Authority);
                }
                let c = self.cases.get_mut(&case).ok_or(Error::Case)?;
                let target = if matches!(event, Event::Close { .. }) {
                    Status::Closed
                } else {
                    Status::Open
                };
                if c.status == target {
                    return Err(Error::Case);
                }
                c.status = target;
            }
        }
        self.history.push(event);
        Ok(())
    }

    /// Administrative case metadata is available only to designated reviewers.
    pub fn case(&self, reviewer: ResidentId, id: CaseId) -> Result<Option<&Case>, Error> {
        if !self.reviewers.contains(&reviewer) {
            return Err(Error::Authority);
        }
        Ok(self.cases.get(&id))
    }

    /// Reviewers can read only the statement attached to a submitted report.
    pub fn report_evidence(
        &self,
        reviewer: ResidentId,
        id: ReportId,
    ) -> Result<Option<Statement>, Error> {
        if !self.reviewers.contains(&reviewer) {
            return Err(Error::Authority);
        }
        let report = self.reports.get(&id).ok_or(Error::Source)?;
        Ok(report.statement.and_then(|statement| {
            self.evidence
                .personal(report.reporter)
                .1
                .into_iter()
                .find(|s| s.id == statement)
        }))
    }

    /// A reporter can retrieve their own submitted reports.
    pub fn personal(&self, resident: ResidentId) -> Vec<Report> {
        self.reports
            .values()
            .filter(|r| r.reporter == resident)
            .copied()
            .collect()
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            evidence: self.evidence.clone(),
            incidents: self.incidents.clone(),
            residents: self.residents.clone(),
            reviewers: self.reviewers.clone(),
            history: self.history.clone(),
        }
    }

    pub fn restore(s: &Snapshot) -> Result<Self, Error> {
        if s.version != 1 || s.history.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut world = Self {
            evidence: s.evidence.clone(),
            incidents: s.incidents.clone(),
            residents: s.residents.clone(),
            reviewers: s.reviewers.clone(),
            reports: BTreeMap::new(),
            cases: BTreeMap::new(),
            by_incident: BTreeMap::new(),
            history: Vec::new(),
        };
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
        Basis, Claim, Event as EvidenceEvent, Observation, ObservationId, Statement, Uncertainty,
    };
    use crate::justice::{Action, Candidate, Kind, Property, Register};
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, ParcelId, Topology};
    use crate::regional::Config;
    use crate::social::SocialWorld;

    fn fixture() -> (Cases, Vec<ResidentId>) {
        let land = LandRegister::fixture();
        let buildings = BuildingRegister::fixture(&Topology::fixture(), &land);
        let social = SocialWorld::new(Config::default(), 0).unwrap();
        let residents = social.residents().to_vec();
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
        let mut evidence = Evidence::new(&register, BTreeSet::from([ids[2]])).unwrap();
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
        (
            Cases::new(
                &evidence,
                &register,
                ids.iter().copied().collect(),
                BTreeSet::from([ids[2]]),
            )
            .unwrap(),
            ids,
        )
    }

    #[test]
    fn voluntary_and_private() {
        let (mut cases, ids) = fixture();
        assert!(cases.case(ids[2], CaseId(1)).unwrap().is_none());
        assert_eq!(cases.case(ids[0], CaseId(1)), Err(Error::Authority));
        let report = Report {
            id: ReportId(1),
            incident: IncidentId(1),
            reporter: ids[1],
            tick: 15,
            statement: Some(StatementId(1)),
        };
        let before = cases.clone();
        assert_eq!(
            cases.apply(Event::Report {
                report: Report {
                    reporter: ids[0],
                    ..report
                },
                case: CaseId(1)
            }),
            Err(Error::Source)
        );
        assert_eq!(cases, before);
        cases
            .apply(Event::Report {
                report,
                case: CaseId(1),
            })
            .unwrap();
        assert_eq!(
            cases.report_evidence(ids[0], report.id),
            Err(Error::Authority)
        );
        assert_eq!(
            cases
                .report_evidence(ids[2], report.id)
                .unwrap()
                .unwrap()
                .id,
            StatementId(1)
        );
        assert!(cases.personal(ids[0]).is_empty());
        assert_eq!(cases.personal(ids[1]), vec![report]);
        assert_eq!(Cases::restore(&cases.snapshot()).unwrap(), cases);
    }

    #[test]
    fn matched_cases() {
        for delay in [1, 10, 100] {
            for attached in [false, true] {
                for reopen in [false, true] {
                    let (mut cases, ids) = fixture();
                    let report = Report {
                        id: ReportId(1),
                        incident: IncidentId(1),
                        reporter: ids[1],
                        tick: 11 + delay,
                        statement: attached.then_some(StatementId(1)),
                    };
                    cases
                        .apply(Event::Report {
                            report,
                            case: CaseId(1),
                        })
                        .unwrap();
                    cases
                        .apply(Event::Close {
                            case: CaseId(1),
                            reviewer: ids[2],
                            tick: report.tick + 1,
                        })
                        .unwrap();
                    cases
                        .apply(Event::Report {
                            report: Report {
                                id: ReportId(2),
                                reporter: ids[0],
                                statement: None,
                                tick: report.tick + 2,
                                ..report
                            },
                            case: CaseId(1),
                        })
                        .unwrap();
                    assert_eq!(
                        cases.case(ids[2], CaseId(1)).unwrap().unwrap().status,
                        Status::Closed
                    );
                    if reopen {
                        cases
                            .apply(Event::Reopen {
                                case: CaseId(1),
                                reviewer: ids[2],
                                tick: report.tick + 3,
                            })
                            .unwrap();
                    }
                    let case = cases.case(ids[2], CaseId(1)).unwrap().unwrap();
                    assert_eq!(case.reports.len(), 2);
                    assert_eq!(
                        case.status,
                        if reopen { Status::Open } else { Status::Closed }
                    );
                    assert_eq!(Cases::restore(&cases.snapshot()).unwrap(), cases);
                    println!("CJ03_ROW delay={delay} attached={attached} reopen={reopen} replay_equal=true");
                }
            }
        }
    }
}
