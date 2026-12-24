//! CJ08 integrated civic review, using explicit synthetic inputs.
use super::{evidence, process, reintegration, reporting, sanctions, workload};
use super::{Action, Candidate, IncidentId, Kind, Property, Register};
use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, ParcelId, Topology};
use crate::regional::Config;
use crate::social::SocialWorld;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn integrated_civic_matrix() {
    for scenario in ["none", "unreported", "unwitnessed", "disputed", "resolved"] {
        let land = LandRegister::fixture();
        let buildings = BuildingRegister::fixture(&Topology::fixture(), &land);
        let residents = SocialWorld::new(Config::default(), 0)
            .unwrap()
            .residents()
            .to_vec();
        let ids: Vec<_> = residents.iter().map(|r| r.id).collect();
        let mut register = Register::new(&land, &buildings, &residents, &[], &[]).unwrap();
        if scenario != "none" {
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
        }
        let mut evidence = evidence::Evidence::new(&register, BTreeSet::from([ids[1]])).unwrap();
        if scenario == "disputed" || scenario == "resolved" {
            evidence
                .apply(evidence::Event::Observe(evidence::Observation {
                    id: evidence::ObservationId(1),
                    incident: IncidentId(1),
                    witness: ids[2],
                    tick: 1,
                    claim: evidence::Claim::Occurrence,
                    uncertainty: evidence::Uncertainty::High,
                }))
                .unwrap();
            evidence
                .apply(evidence::Event::State(evidence::Statement {
                    id: evidence::StatementId(1),
                    incident: IncidentId(1),
                    speaker: ids[2],
                    tick: 2,
                    claim: evidence::Claim::Occurrence,
                    uncertainty: evidence::Uncertainty::High,
                    basis: evidence::Basis::Personal(evidence::ObservationId(1)),
                }))
                .unwrap();
        }
        let mut cases = reporting::Cases::new(
            &evidence,
            &register,
            ids.iter().copied().collect(),
            BTreeSet::from([ids[1], ids[2]]),
        )
        .unwrap();
        if !matches!(scenario, "none" | "unreported") {
            cases
                .apply(reporting::Event::Report {
                    report: reporting::Report {
                        id: reporting::ReportId(1),
                        incident: IncidentId(1),
                        reporter: ids[2],
                        tick: 3,
                        statement: if scenario == "unwitnessed" {
                            None
                        } else {
                            Some(evidence::StatementId(1))
                        },
                    },
                    case: reporting::CaseId(1),
                })
                .unwrap();
        }
        assert_eq!(reporting::Cases::restore(&cases.snapshot()).unwrap(), cases);
        let mut work = workload::Workload::new(
            &cases,
            &[workload::Reviewer {
                id: ids[1],
                minutes_per_period: 10,
                qualified: true,
            }],
        )
        .unwrap();
        let mut p = process::Process::new(
            &cases,
            BTreeSet::from([ids[0]]),
            BTreeSet::from([ids[1], ids[2]]),
        )
        .unwrap();
        if !matches!(scenario, "none" | "unreported") {
            work.apply(workload::Event::Queue(workload::Task {
                id: 1,
                case: reporting::CaseId(1),
                report: reporting::ReportId(1),
                work: 8,
                travel: 2,
            }))
            .unwrap();
            work.apply(workload::Event::Review {
                task: 1,
                reviewer: ids[1],
                period: 1,
            })
            .unwrap();
            p.apply(process::Event::Open {
                id: process::ProceedingId(1),
                case: reporting::CaseId(1),
                subject: ids[0],
                reviewer: ids[1],
                tick: 4,
                deadline: 12,
            })
            .unwrap();
            p.apply(process::Event::Notice {
                id: process::ProceedingId(1),
                tick: 5,
            })
            .unwrap();
            p.apply(process::Event::Decide {
                id: process::ProceedingId(1),
                reviewer: ids[1],
                tick: 6,
                finding: if scenario == "resolved" {
                    process::Finding::Supported
                } else {
                    process::Finding::Unsupported
                },
                reason: 1,
                evidence_count: if scenario == "resolved" { 1 } else { 0 },
            })
            .unwrap();
        }
        assert_eq!(workload::Workload::restore(&work.snapshot()).unwrap(), work);
        assert_eq!(process::Process::restore(&p.snapshot()).unwrap(), p);
        let mut ledger = sanctions::Ledger::new(
            &p,
            vec![ids[1]],
            20,
            BTreeMap::from([
                (sanctions::Account::Treasury, 0),
                (sanctions::Account::Resident(ids[0]), 100),
                (sanctions::Account::Resident(ids[2]), 0),
            ]),
        )
        .unwrap();
        let custody = sanctions::Custody::new(&p, vec![ids[1]], 1, 5).unwrap();
        if scenario == "resolved" {
            ledger
                .apply(sanctions::Event::Order {
                    order: sanctions::Order {
                        proceeding: process::ProceedingId(1),
                        subject: ids[0],
                        fine: 5,
                        victim: Some(ids[2]),
                        restitution: 10,
                        stated_loss: 10,
                    },
                    reviewer: ids[1],
                    tick: 7,
                })
                .unwrap();
            ledger
                .apply(sanctions::Event::Pay(sanctions::Payment {
                    proceeding: process::ProceedingId(1),
                    from: ids[0],
                    amount: 15,
                    tick: 8,
                }))
                .unwrap();
            assert_eq!(ledger.balance(sanctions::Account::Resident(ids[0])), 85);
            assert_eq!(ledger.balance(sanctions::Account::Resident(ids[2])), 10);
        }
        assert_eq!(
            sanctions::Ledger::restore(&ledger.snapshot()).unwrap(),
            ledger
        );
        let mut social =
            reintegration::Reintegration::new(&ledger, &custody, ids.iter().copied().collect())
                .unwrap();
        if scenario == "resolved" {
            social
                .apply(reintegration::Event::Discharge {
                    proceeding: process::ProceedingId(1),
                    resident: ids[0],
                    tick: 9,
                })
                .unwrap();
        }
        assert_eq!(social.personal_tie(ids[1], ids[0]).unwrap().trust, 50);
        assert_eq!(
            reintegration::Reintegration::restore(&social.snapshot()).unwrap(),
            social
        );
        println!("CJ08_ROW scenario={scenario} replay=true");
    }
}
