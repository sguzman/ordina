//! EL08 integrated electrical review. The physical and social layers remain uncoupled.
use super::dispatch::{Dispatch, Request};
use super::maintenance::{Maintenance, Skill, Status};
use super::service::BuildingService;
use super::tariff::{Billing, Binding, Tariff};
use super::{BusId, ElectricalTopology, ProtectionId};
use crate::economy::{AccountId, CommandId};
use crate::physical::buildings::BuildingRegister;
use crate::physical::roads::{RoadGraph, TravelMode};
use crate::physical::zoning::LandRegister;
use crate::physical::{PhysicalWorld, Topology};
use crate::regional::{Config, Input};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn integrated_electrical_matrix() {
    let sites = Topology::fixture();
    let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
    let grid = ElectricalTopology::fixture(&sites, &buildings).unwrap();
    let roads = RoadGraph::fixture(&sites, &buildings);
    let service = BuildingService::fixture(&grid).unwrap();
    for building in buildings.buildings() {
        let entrance = roads.entrance(building.id).unwrap();
        assert!(roads
            .route(
                roads.gateway(),
                entrance,
                TravelMode::ServiceVehicle,
                &BTreeSet::new()
            )
            .unwrap()
            .is_some());
    }
    for seed in [0, 1, 42] {
        for reserve in [1500, 20_000] {
            for days in [90, 365] {
                let config = Config {
                    regional_cash: reserve,
                    ..Config::default()
                };
                let mut prior = PhysicalWorld::with_condition(config, seed).unwrap();
                let mut baseline = PhysicalWorld::with_roads(config, seed).unwrap();
                for _ in 0..days {
                    prior.apply(Input::Advance(1)).unwrap();
                    baseline.apply(Input::Advance(1)).unwrap();
                    assert_eq!(prior.social(), baseline.social());
                    assert_eq!(prior.land(), baseline.land());
                    assert_eq!(prior.roads(), baseline.roads());
                }
                assert_eq!(PhysicalWorld::restore(&prior.snapshot()).unwrap(), prior);
                for mode in ["normal", "shortage", "fault", "repair", "tariff"] {
                    let bindings: BTreeMap<_, _> = service
                        .ratings()
                        .keys()
                        .enumerate()
                        .map(|(i, &p)| {
                            (
                                p,
                                Binding {
                                    account: AccountId(i as u64 + 1),
                                    priority: (i % 3) as u8,
                                },
                            )
                        })
                        .collect();
                    let mut accounts: Vec<_> =
                        bindings.values().map(|b| (b.account, reserve)).collect();
                    accounts.push((AccountId(1000), 0));
                    let tariff = Tariff {
                        period_hours: 24,
                        threshold_wh: 1000,
                        rate: if mode == "tariff" { 20 } else { 2 },
                        excess_rate: if mode == "tariff" { 40 } else { 4 },
                        grace_periods: 2,
                    };
                    let genesis = Billing::new(
                        tariff,
                        &service,
                        bindings.clone(),
                        AccountId(1000),
                        &accounts,
                    )
                    .unwrap();
                    let mut billing = genesis.clone();
                    let mut maintenance = Maintenance::new(&grid, &sites, &roads).unwrap();
                    let mut dispatch = Dispatch::new(&grid, 10_000_000, 10_000).unwrap();
                    let mut delivered = 0u128;
                    let mut unmet = 0u128;
                    let mut losses = 0u128;
                    let mut curtailed = 0u128;
                    let mut paid = 0u128;
                    let mut repaired = false;
                    for day in 0..days {
                        if day == 30 && (mode == "fault" || mode == "repair") {
                            maintenance.fault(ProtectionId(1)).unwrap();
                            if mode == "repair" {
                                maintenance.report(ProtectionId(1)).unwrap();
                                maintenance.assign(ProtectionId(1)).unwrap();
                            }
                        }
                        maintenance.advance(24).unwrap();
                        if mode == "repair"
                            && !repaired
                            && maintenance
                                .orders()
                                .get(&ProtectionId(1))
                                .is_some_and(|o| o.status == Status::Complete)
                        {
                            maintenance.reset(ProtectionId(1)).unwrap();
                            repaired = true;
                        }
                        assert!(maintenance.stock(Skill::Line).balanced());
                        assert!(maintenance.stock(Skill::Transformer).balanced());
                        let watts = if mode == "shortage" && (30..60).contains(&day) {
                            8000
                        } else {
                            60_000
                        };
                        let interval = dispatch
                            .step(Request {
                                hours: 24,
                                demand_wh: watts * 24,
                            })
                            .unwrap();
                        assert_eq!(
                            interval.request.demand_wh,
                            interval.served_wh + interval.unmet_wh
                        );
                        assert_eq!(
                            interval.charge_input_wh,
                            interval.stored_added_wh + interval.charge_loss_wh
                        );
                        let mut protection = maintenance.protection().clone();
                        let duty = service
                            .devices()
                            .keys()
                            .map(|&id| (id, (500 + (seed + day as u64 + id.0) % 501) as u16))
                            .collect();
                        let report = billing
                            .serve(
                                &service,
                                &mut protection,
                                24,
                                &BTreeMap::from([(BusId(1), interval.served_wh)]),
                                &duty,
                            )
                            .unwrap();
                        assert!(report.flow.balanced());
                        let used: u64 = report.flow.sources_used.values().sum();
                        assert!(used <= interval.served_wh);
                        curtailed += u128::from(interval.served_wh - used);
                        delivered += report
                            .devices
                            .values()
                            .map(|v| u128::from(v.delivered_wh))
                            .sum::<u128>();
                        unmet += report
                            .devices
                            .values()
                            .map(|v| u128::from(v.unmet_wh))
                            .sum::<u128>();
                        losses += report
                            .flow
                            .edges
                            .values()
                            .map(|v| u128::from(v.loss_wh))
                            .sum::<u128>();
                        billing.close().unwrap();
                        for account in bindings.values().map(|b| b.account) {
                            let due: u64 = billing
                                .invoices()
                                .iter()
                                .filter(|i| i.account == account)
                                .map(|i| i.unpaid)
                                .sum();
                            let amount = due.min(billing.cash().cash(account).unwrap());
                            if amount > 0 {
                                billing
                                    .pay(CommandId(day as u64 * 100 + account.0), account, amount)
                                    .unwrap();
                                paid += u128::from(amount);
                            }
                        }
                        assert_eq!(billing.cash().total_cash(), genesis.cash().total_cash());
                        if day == days / 2 {
                            billing =
                                Billing::restore(genesis.clone(), &billing.snapshot()).unwrap();
                            maintenance = Maintenance::restore(
                                &grid,
                                &sites,
                                &roads,
                                &maintenance.snapshot(),
                            )
                            .unwrap();
                            dispatch = Dispatch::restore(&grid, &dispatch.snapshot()).unwrap();
                        }
                    }
                    assert_eq!(
                        Billing::restore(genesis, &billing.snapshot()).unwrap(),
                        billing
                    );
                    assert_eq!(
                        Maintenance::restore(&grid, &sites, &roads, &maintenance.snapshot())
                            .unwrap(),
                        maintenance
                    );
                    assert_eq!(
                        Dispatch::restore(&grid, &dispatch.snapshot()).unwrap(),
                        dispatch
                    );
                    assert_eq!(billing.cash().cash(AccountId(1000)), Some(paid as u64));
                    if mode == "repair" {
                        assert!(repaired);
                    }
                    println!("EL08_ROW seed={seed} reserve={reserve} days={days} mode={mode} delivered={delivered} unmet={unmet} losses={losses} curtailed={curtailed} paid={paid} repaired={repaired} balanced=true replay_equal=true");
                }
            }
        }
    }
}
