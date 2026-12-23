//! P07: integrated physical review with an explicit owner stop gate.
use super::buildings::BuildingId;
use super::damage::{Damage, Target};
use super::repairs::{CrewId, OrderState, RepairError, RepairWorld, Skill};
use super::roads::TravelMode;
use super::zoning::{Holder, Reason, Use};
use super::{ParcelId, PhysicalWorld};
use crate::regional::{Config, Input};

#[test]
fn integrated_physical_matrix() {
    for seed in [0, 1, 42] {
        for reserve in [1500, 20_000] {
            for days in [90, 365] {
                for mode in ["normal", "damage", "repair", "isolated"] {
                    let config = Config {
                        regional_cash: reserve,
                        ..Config::default()
                    };
                    let mut world = RepairWorld::new(config, seed).unwrap();
                    let mut prior = PhysicalWorld::with_condition(config, seed).unwrap();
                    let graph = world.roads();
                    let home = graph.entrance(BuildingId(1)).unwrap();
                    let shop = graph.entrance(BuildingId(4)).unwrap();
                    let route = graph
                        .route(home, shop, TravelMode::Walking, &Default::default())
                        .unwrap()
                        .unwrap();
                    let road = if mode == "isolated" {
                        *route.edges.last().unwrap()
                    } else {
                        route.edges[1]
                    };
                    for day in 1..=days {
                        if mode != "normal" && (day == 31 || day == 61) {
                            let capacity = if day == 31 { 3 } else { 12 };
                            world.apply(Input::SupplyCapacity(capacity)).unwrap();
                            prior.apply(Input::SupplyCapacity(capacity)).unwrap();
                        }
                        world.apply(Input::Advance(1)).unwrap();
                        prior.apply(Input::Advance(1)).unwrap();
                        if mode != "normal" && day == 31 {
                            let damage = Damage {
                                id: 1,
                                target: Target::Road(road),
                                loss: 1000,
                            };
                            world.damage(damage).unwrap();
                            prior.damage(damage).unwrap();
                            if mode == "repair" {
                                let order = world.report(damage.target).unwrap();
                                world.assign(order, CrewId(2)).unwrap();
                            } else if mode == "isolated" {
                                world.report(damage.target).unwrap();
                            }
                        }
                        if mode != "normal" && day == 61 {
                            for (id, building) in [(2, BuildingId(4)), (3, BuildingId(2))] {
                                let damage = Damage {
                                    id,
                                    target: Target::Building(building),
                                    loss: 1000,
                                };
                                world.damage(damage).unwrap();
                                prior.damage(damage).unwrap();
                                if mode == "repair" {
                                    let order = world.report(damage.target).unwrap();
                                    if id == 2 {
                                        world.assign(order, CrewId(1)).unwrap();
                                    } else {
                                        assert_eq!(
                                            world.assign(order, CrewId(3)),
                                            Err(RepairError::InsufficientMaterials)
                                        );
                                    }
                                } else if mode == "isolated" && id == 2 {
                                    let order = world.report(damage.target).unwrap();
                                    assert_eq!(
                                        world.assign(order, CrewId(1)),
                                        Err(RepairError::NoRoute)
                                    );
                                }
                            }
                        }
                        assert_eq!(world.social(), prior.social());
                        assert_eq!(world.land(), prior.land().unwrap());
                        assert_eq!(world.roads(), prior.roads().unwrap());
                        if day == days / 2 {
                            world = RepairWorld::restore(&world.snapshot()).unwrap();
                        }
                    }
                    let bytes = world.snapshot();
                    assert_eq!(RepairWorld::restore(&bytes).unwrap(), world);
                    let land = world.land();
                    let parcel = ParcelId(4);
                    let title = land.record(parcel).unwrap().title;
                    assert_eq!(
                        land.evaluate(Holder::Municipality, parcel, Use::Commercial)
                            .reason,
                        Reason::NotTitleHolder
                    );
                    assert_eq!(
                        land.evaluate(title, parcel, Use::Utility).reason,
                        Reason::ProhibitedUse
                    );
                    assert_eq!(
                        land.evaluate(title, parcel, Use::Commercial).reason,
                        Reason::AlreadyExisting
                    );
                    let closed = world.condition().failed_roads();
                    let walk = world
                        .roads()
                        .route(home, shop, TravelMode::Walking, &closed)
                        .unwrap()
                        .map(|r| r.metres);
                    let available = world.condition().building_available(BuildingId(4)).unwrap();
                    let completed = world
                        .orders()
                        .iter()
                        .filter(|o| matches!(o.state, OrderState::Complete { .. }))
                        .count();
                    let pending = world.orders().len() - completed;
                    assert_eq!(
                        walk,
                        match mode {
                            "normal" | "repair" => Some(380),
                            "damage" => Some(680),
                            "isolated" => None,
                            _ => unreachable!(),
                        }
                    );
                    assert_eq!(available, mode == "normal" || mode == "repair");
                    assert_eq!(completed, if mode == "repair" { 2 } else { 0 });
                    assert!(world.stock(Skill::Building).balanced());
                    assert!(world.stock(Skill::Road).balanced());
                    let labor: u64 = world.crews().iter().map(|c| c.labor_seconds).sum();
                    let credited: u64 = world.orders().iter().map(|o| o.labor_done).sum();
                    assert_eq!(labor, credited);
                    for crew in world.crews() {
                        assert!(
                            crew.travel_seconds + crew.labor_seconds <= days * crew.daily_seconds
                        );
                    }
                    println!(
                        "P07_ROW seed={seed} reserve={reserve} days={days} mode={mode} walk_m={walk:?} shop_available={available} completed={completed} pending={pending} building_used={} road_used={} labor_s={labor} zoning_rejected=true prior_equal=true replay_equal=true",
                        world.stock(Skill::Building).used,
                        world.stock(Skill::Road).used
                    );
                }
            }
        }
    }
}
