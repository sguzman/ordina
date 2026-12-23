//! WA08 integrated water review. Scenario assumptions are provisional.
use super::{billing, coupling, distribution, maintenance, plumbing, sewer, supply};
use super::{NodeId, PipeId, WaterTopology};
use crate::economy::{AccountId, CommandId};
use crate::electrical::protection::ProtectionWorld;
use crate::electrical::service::{BuildingService, LoadKind};
use crate::electrical::{BusId, ElectricalTopology};
use crate::physical::roads::RoadGraph;
use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, PhysicalWorld, Topology};
use crate::regional::{Config, Input};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn prior_layers_remain_unchanged() {
    for seed in [0, 1, 42] {
        for reserve in [1500, 20_000] {
            for days in [90, 365] {
                let config = Config {
                    regional_cash: reserve,
                    ..Config::default()
                };
                let mut world = PhysicalWorld::with_condition(config, seed).unwrap();
                let mut prior = PhysicalWorld::with_roads(config, seed).unwrap();
                for _ in 0..days {
                    world.apply(Input::Advance(1)).unwrap();
                    prior.apply(Input::Advance(1)).unwrap();
                    assert_eq!(world.social(), prior.social());
                    assert_eq!(world.land(), prior.land());
                    assert_eq!(world.roads(), prior.roads());
                }
                assert_eq!(PhysicalWorld::restore(&world.snapshot()).unwrap(), world);
            }
        }
    }
}

#[test]
#[ignore = "Run the full 90/365-day integrated matrix through scripts/check.sh"]
fn integrated_water_matrix() {
    let sites = Topology::fixture();
    let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
    let water = WaterTopology::fixture(&sites, &buildings).unwrap();
    let roads = RoadGraph::fixture(&sites, &buildings);
    let grid = ElectricalTopology::fixture(&sites, &buildings).unwrap();
    let service = BuildingService::fixture(&grid).unwrap();
    let pump = water
        .inventory()
        .nodes
        .iter()
        .find(|n| n.id == NodeId(4))
        .unwrap();
    let super::Kind::Pump { electricity, .. } = pump.kind else {
        panic!("pump")
    };
    let device = service
        .devices()
        .values()
        .find(|d| d.port == electricity && d.kind == LoadKind::Pump)
        .unwrap()
        .id;
    let priorities: BTreeMap<_, _> = water
        .inventory()
        .fixtures
        .iter()
        .map(|f| (f.id, (f.id.0 % 3) as u8))
        .collect();
    let bindings: BTreeMap<_, _> = priorities
        .iter()
        .map(|(&id, &priority)| {
            (
                id,
                billing::Binding {
                    account: AccountId(1),
                    priority,
                },
            )
        })
        .collect();
    let inv = water.inventory();
    for seed in [0, 1, 42] {
        for reserve in [1500, 20_000] {
            for days in [90, 365] {
                for mode in ["normal", "drought", "leak", "pump", "storm"] {
                    let source_stock = if mode == "drought" {
                        100_000
                    } else {
                        2_000_000
                    };
                    let supply_genesis = supply::Supply::new(
                        &water,
                        BTreeMap::from([(
                            NodeId(1),
                            supply::SourceStock {
                                liters: source_stock,
                                quality: supply::Quality::Clear,
                            },
                        )]),
                        BTreeMap::from([(
                            NodeId(2),
                            supply::TreatmentPolicy {
                                accepts: supply::Quality::Turbid,
                                recovery_permille: 900,
                            },
                        )]),
                        BTreeMap::from([(NodeId(3), 10_000)]),
                    )
                    .unwrap();
                    let mut supply = supply_genesis.clone();
                    let network = distribution::Distribution::new(
                        &water,
                        distribution::Settings {
                            elevation_mm: inv
                                .nodes
                                .iter()
                                .filter(|n| n.medium == super::Medium::Potable)
                                .map(|n| (n.id, 0))
                                .collect(),
                            loss_mm_per_m: inv.pipes.iter().map(|p| (p.id, 1)).collect(),
                            leak_permille: inv
                                .pipes
                                .iter()
                                .map(|p| (p.id, if mode == "leak" { 200 } else { 0 }))
                                .collect(),
                            minimum_head_mm: 1000,
                        },
                    )
                    .unwrap();
                    let configs = inv
                        .fixtures
                        .iter()
                        .map(|f| {
                            (
                                f.id,
                                plumbing::Config {
                                    potable_capacity: 1000,
                                    wastewater_capacity: 1000,
                                    return_permille: 800,
                                    repair_parts: 2,
                                    repair_hours: 3,
                                },
                            )
                        })
                        .collect();
                    let opening = inv
                        .fixtures
                        .iter()
                        .map(|f| {
                            (
                                f.id,
                                plumbing::Indoor {
                                    potable: 100,
                                    wastewater: 0,
                                    interrupted: false,
                                    contaminated: false,
                                },
                            )
                        })
                        .collect();
                    let mut plumbing =
                        plumbing::Plumbing::new(&water, configs, opening, 10).unwrap();
                    let mut sewer = sewer::Sewer::new(
                        &water,
                        BTreeMap::from([(NodeId(6), 10_000)]),
                        BTreeMap::from([(
                            NodeId(6),
                            sewer::Catchment {
                                area_m2: 1000,
                                runoff_permille: 800,
                            },
                        )]),
                        BTreeMap::from([(NodeId(6), 0)]),
                    )
                    .unwrap();
                    let mut work = maintenance::Maintenance::new(
                        &water,
                        &sites,
                        &roads,
                        BTreeMap::new(),
                        BTreeMap::from([
                            (maintenance::Skill::Pipe, 2),
                            (maintenance::Skill::Plant, 3),
                        ]),
                    )
                    .unwrap();
                    let mut billing = billing::Billing::new(
                        &water,
                        billing::Tariff {
                            period_hours: 24,
                            rate: 2,
                        },
                        bindings.clone(),
                        AccountId(2),
                        &[(AccountId(1), reserve), (AccountId(2), 0)],
                    )
                    .unwrap();
                    let mut protection = ProtectionWorld::new(&grid);
                    let mut delivered = 0u128;
                    let mut unmet = 0u128;
                    let mut overflow = 0u128;
                    let mut rainfall = 0u128;
                    let mut pump_wh = 0u128;
                    let mut paid = 0u128;
                    let mut repairs = 0;
                    for day in 0..days {
                        let shock = (30..60).contains(&day);
                        let target = if mode == "leak" {
                            maintenance::Target::Pipe(PipeId(10))
                        } else {
                            maintenance::Target::Plant(NodeId(4))
                        };
                        if day == 30 && (mode == "leak" || mode == "pump") {
                            work.apply(maintenance::Command::Fault(target)).unwrap();
                            work.apply(maintenance::Command::Report(target)).unwrap();
                        }
                        if day == 60 && (mode == "leak" || mode == "pump") {
                            let skill = if mode == "leak" {
                                maintenance::Skill::Pipe
                            } else {
                                maintenance::Skill::Plant
                            };
                            assert_eq!(work.next(skill, &BTreeSet::new()), Some(target));
                            work.apply(maintenance::Command::Assign {
                                target,
                                closed_roads: BTreeSet::new(),
                            })
                            .unwrap();
                        }
                        if day == 60 && (mode == "leak" || mode == "pump") {
                            work.apply(maintenance::Command::Advance(24)).unwrap();
                            assert!(work.available(target));
                            repairs += 1;
                        }
                        assert!(work.stock(maintenance::Skill::Pipe).balanced());
                        assert!(work.stock(maintenance::Skill::Plant).balanced());
                        let demand: BTreeMap<_, _> = inv
                            .fixtures
                            .iter()
                            .map(|f| (f.id, 250 + (seed + day as u64 + f.id.0) % 51))
                            .collect();
                        let raw = supply.sources()[&NodeId(1)].liters;
                        let room = 100_000 - supply.tanks()[&NodeId(3)];
                        let process_liters = raw.min(room).min(2000);
                        let process = (process_liters > 0).then_some(supply::Process {
                            source: NodeId(1),
                            treatment: NodeId(2),
                            tank: NodeId(3),
                            liters: process_liters,
                        });
                        let isolated = work.isolated();
                        let mut incoming = BTreeMap::new();
                        if work.available(maintenance::Target::Plant(NodeId(4))) {
                            let electric = if mode == "pump" && shock {
                                0
                            } else {
                                60_000 * 24
                            };
                            let request = coupling::Request {
                                hours: 24,
                                tank: NodeId(3),
                                pump: NodeId(4),
                                device,
                                process,
                                liters_per_kwh: 5000,
                                head_mm: 20_000,
                                max_liters: 10_000,
                                demand: demand.clone(),
                                closed: BTreeSet::new(),
                                isolated: isolated.clone(),
                                electric_supply: BTreeMap::from([(BusId(1), electric)]),
                                duty: BTreeMap::new(),
                            };
                            let report = coupling::step_prioritized(
                                &mut supply,
                                &network,
                                &service,
                                &mut protection,
                                &request,
                                &priorities,
                            )
                            .unwrap();
                            assert!(report.water.balanced() && report.electricity.flow.balanced());
                            assert_eq!(
                                report.delivered_wh,
                                report.productive_wh + report.unused_wh
                            );
                            assert_eq!(
                                report.supply.released,
                                report.water.sources_used[&NodeId(4)]
                            );
                            pump_wh += u128::from(report.delivered_wh);
                            incoming = plumbing::Plumbing::incoming(&report.water).unwrap();
                        } else {
                            supply
                                .step(supply::Request {
                                    hours: 24,
                                    process,
                                    release: None,
                                })
                                .unwrap();
                        }
                        assert!(supply.balanced());
                        let receipt = plumbing
                            .step(plumbing::Request {
                                hours: 24,
                                incoming,
                                demand,
                                sewer_accept: inv.fixtures.iter().map(|f| (f.id, 1000)).collect(),
                                incidents: BTreeMap::new(),
                                repairs: Vec::new(),
                                parts_available: 0,
                                crew_hours: 0,
                            })
                            .unwrap();
                        delivered += receipt
                            .fixtures
                            .values()
                            .map(|a| u128::from(a.used))
                            .sum::<u128>();
                        unmet += receipt
                            .fixtures
                            .values()
                            .map(|a| u128::from(a.unmet))
                            .sum::<u128>();
                        let drain = sewer
                            .step(sewer::Request {
                                hours: 24,
                                buildings: sewer::Sewer::from_plumbing(&receipt),
                                rain_mm: if mode == "storm" && shock {
                                    BTreeMap::from([(NodeId(6), 10)])
                                } else {
                                    BTreeMap::new()
                                },
                                closed: BTreeSet::new(),
                                isolated,
                            })
                            .unwrap();
                        assert!(drain.balanced());
                        rainfall += drain.rainfall;
                        overflow += drain
                            .overflow
                            .values()
                            .map(|&n| u128::from(n))
                            .sum::<u128>();
                        billing.read(24, &receipt).unwrap();
                        billing.close().unwrap();
                        let due: u64 = billing.invoices().iter().map(|i| i.unpaid).sum();
                        let amount = due.min(billing.cash().cash(AccountId(1)).unwrap());
                        if amount > 0 {
                            billing
                                .pay(CommandId(day as u64 + 1), AccountId(1), amount)
                                .unwrap();
                            paid += u128::from(amount);
                        }
                        assert_eq!(billing.cash().total_cash(), u128::from(reserve));
                        if day == days / 2 {
                            supply =
                                supply::Supply::restore(supply_genesis.clone(), &supply.snapshot())
                                    .unwrap();
                            plumbing =
                                plumbing::Plumbing::restore(&water, &plumbing.snapshot()).unwrap();
                            sewer = sewer::Sewer::restore(&water, &sewer.snapshot()).unwrap();
                            work = maintenance::Maintenance::restore(&work.snapshot()).unwrap();
                            billing = billing::Billing::restore(&billing.snapshot()).unwrap();
                            protection =
                                ProtectionWorld::restore(&grid, &protection.snapshot()).unwrap();
                        }
                    }
                    assert_eq!(
                        supply::Supply::restore(supply_genesis, &supply.snapshot()).unwrap(),
                        supply
                    );
                    assert_eq!(
                        plumbing::Plumbing::restore(&water, &plumbing.snapshot()).unwrap(),
                        plumbing
                    );
                    assert_eq!(
                        sewer::Sewer::restore(&water, &sewer.snapshot()).unwrap(),
                        sewer
                    );
                    assert_eq!(
                        maintenance::Maintenance::restore(&work.snapshot()).unwrap(),
                        work
                    );
                    assert_eq!(
                        billing::Billing::restore(&billing.snapshot()).unwrap(),
                        billing
                    );
                    assert_eq!(billing.cash().cash(AccountId(2)), Some(paid as u64));
                    assert_eq!(repairs, usize::from(mode == "leak" || mode == "pump"));
                    println!("WA08_ROW seed={seed} reserve={reserve} days={days} mode={mode} used={delivered} unmet={unmet} overflow={overflow} rain={rainfall} pump_wh={pump_wh} paid={paid} repairs={repairs} balanced=true replay_equal=true");
                }
            }
        }
    }
}
