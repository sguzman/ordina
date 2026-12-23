//! P06: finite administrative work orders, travel, labor and materials.
use super::buildings::BuildingId;
use super::damage::{ConditionRegister, Damage, DamageError, Incident, Target, MAX_CONDITION};
use super::roads::{EdgeKind, RoadEdgeId, RoadGraph, RoadNodeId, TravelMode};
use super::PhysicalWorld;
use crate::circulation::MAX_DAYS;
use crate::economy::Reject;
use crate::regional::{Config, Input};
use crate::social::SocialWorld;

const MAGIC: &[u8; 8] = b"ORDPHY06";
const RECORD_BYTES: usize = 27;
const ACTION_LIMIT: usize = 2048;
const ORDER_LIMIT: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct OrderId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CrewId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skill {
    Building,
    Road,
}

impl Skill {
    fn of(target: Target) -> Self {
        match target {
            Target::Building(_) => Self::Building,
            Target::Road(_) => Self::Road,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Building => 0,
            Self::Road => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderState {
    Reported,
    Assigned(CrewId),
    Complete { day: u64, restored: u16 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub target: Target,
    pub reported_day: u64,
    pub observed: u16,
    pub scope: u16,
    pub materials: u16,
    pub labor_required: u64,
    pub labor_done: u64,
    pub state: OrderState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Transit {
    edge: RoadEdgeId,
    to: RoadNodeId,
    remaining: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crew {
    pub id: CrewId,
    pub skill: Skill,
    pub location: RoadNodeId,
    pub daily_seconds: u64,
    pub busy: Option<OrderId>,
    pub travel_seconds: u64,
    pub labor_seconds: u64,
    transit: Option<Transit>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stock {
    pub initial: u16,
    pub free: u16,
    pub reserved: u16,
    pub used: u16,
}

impl Stock {
    fn new(initial: u16) -> Self {
        Self {
            initial,
            free: initial,
            reserved: 0,
            used: 0,
        }
    }

    pub fn balanced(self) -> bool {
        u32::from(self.initial)
            == u32::from(self.free) + u32::from(self.reserved) + u32::from(self.used)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepairError {
    UnknownTarget,
    NoDamage,
    DuplicateOrder,
    Capacity,
    UnknownOrder,
    UnknownCrew,
    Busy,
    WrongSkill,
    NoRoute,
    InsufficientMaterials,
    InvalidState,
    Damage(DamageError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Damage(Damage),
    Report(Target),
    Assign(OrderId, CrewId),
    Cancel(OrderId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Entry {
    day: u64,
    action: Action,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairWorld {
    inner: PhysicalWorld,
    orders: Vec<Order>,
    crews: Vec<Crew>,
    stocks: [Stock; 2],
    journal: Vec<Entry>,
}

impl RepairWorld {
    pub fn new(config: Config, seed: u64) -> Result<Self, Reject> {
        let inner = PhysicalWorld::with_condition(config, seed)?;
        let depot = inner.roads().unwrap().gateway();
        let crews = [
            (Skill::Building, 14_400),
            (Skill::Road, 10_800),
            (Skill::Building, 7_200),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (skill, daily_seconds))| Crew {
            id: CrewId(i as u64 + 1),
            skill,
            location: depot,
            daily_seconds,
            busy: None,
            travel_seconds: 0,
            labor_seconds: 0,
            transit: None,
        })
        .collect();
        Ok(Self {
            inner,
            orders: Vec::new(),
            crews,
            stocks: [Stock::new(12), Stock::new(10)],
            journal: Vec::new(),
        })
    }

    pub fn day(&self) -> u64 {
        self.inner.condition().unwrap().day()
    }
    pub fn condition(&self) -> &ConditionRegister {
        self.inner.condition().unwrap()
    }
    pub fn roads(&self) -> &RoadGraph {
        self.inner.roads().unwrap()
    }
    pub fn land(&self) -> &super::zoning::LandRegister {
        self.inner.land().unwrap()
    }
    pub fn social(&self) -> &SocialWorld {
        self.inner.social()
    }
    pub fn orders(&self) -> &[Order] {
        &self.orders
    }
    pub fn crews(&self) -> &[Crew] {
        &self.crews
    }
    pub fn stock(&self, skill: Skill) -> Stock {
        self.stocks[skill.index()]
    }

    fn destination(&self, target: Target) -> Option<RoadNodeId> {
        match target {
            Target::Building(id) => self.roads().entrance(id),
            Target::Road(id) => self
                .roads()
                .edges()
                .iter()
                .find(|edge| edge.id == id)
                .map(|edge| edge.a),
        }
    }

    fn route_exists(&self, from: RoadNodeId, to: RoadNodeId) -> bool {
        self.roads()
            .route(
                from,
                to,
                TravelMode::ServiceVehicle,
                &self.condition().failed_roads(),
            )
            .expect("fixture nodes and closures are valid")
            .is_some()
    }

    pub fn damage(&mut self, damage: Damage) -> Result<Incident, RepairError> {
        self.apply_action(Action::Damage(damage))?;
        Ok(*self.condition().incidents().last().unwrap())
    }

    pub fn report(&mut self, target: Target) -> Result<OrderId, RepairError> {
        self.apply_action(Action::Report(target))?;
        Ok(self.orders.last().unwrap().id)
    }

    pub fn assign(&mut self, order: OrderId, crew: CrewId) -> Result<(), RepairError> {
        self.apply_action(Action::Assign(order, crew))
    }

    pub fn cancel(&mut self, order: OrderId) -> Result<(), RepairError> {
        self.apply_action(Action::Cancel(order))
    }

    fn order_index(&self, id: OrderId) -> Result<usize, RepairError> {
        self.orders
            .iter()
            .position(|order| order.id == id)
            .ok_or(RepairError::UnknownOrder)
    }

    fn crew_index(&self, id: CrewId) -> Result<usize, RepairError> {
        self.crews
            .iter()
            .position(|crew| crew.id == id)
            .ok_or(RepairError::UnknownCrew)
    }

    fn apply_action(&mut self, action: Action) -> Result<(), RepairError> {
        if self.journal.len() >= ACTION_LIMIT {
            return Err(RepairError::Capacity);
        }
        let day = self.day();
        match action {
            Action::Damage(command) => {
                self.inner.damage(command).map_err(RepairError::Damage)?;
            }
            Action::Report(target) => {
                let observed = self
                    .condition()
                    .condition(target)
                    .ok_or(RepairError::UnknownTarget)?;
                if observed == MAX_CONDITION {
                    return Err(RepairError::NoDamage);
                }
                if self
                    .orders
                    .iter()
                    .any(|o| o.target == target && !matches!(o.state, OrderState::Complete { .. }))
                {
                    return Err(RepairError::DuplicateOrder);
                }
                if self.orders.len() >= ORDER_LIMIT {
                    return Err(RepairError::Capacity);
                }
                let scope = MAX_CONDITION - observed;
                self.orders.push(Order {
                    id: OrderId(self.orders.len() as u64 + 1),
                    target,
                    reported_day: day,
                    observed,
                    scope,
                    materials: scope.div_ceil(100),
                    labor_required: u64::from(scope) * 60,
                    labor_done: 0,
                    state: OrderState::Reported,
                });
            }
            Action::Assign(id, crew_id) => {
                let oi = self.order_index(id)?;
                let ci = self.crew_index(crew_id)?;
                let order = self.orders[oi];
                let crew = self.crews[ci];
                if order.state != OrderState::Reported {
                    return Err(RepairError::InvalidState);
                }
                if crew.busy.is_some() {
                    return Err(RepairError::Busy);
                }
                if crew.skill != Skill::of(order.target) {
                    return Err(RepairError::WrongSkill);
                }
                let dest = self
                    .destination(order.target)
                    .ok_or(RepairError::UnknownTarget)?;
                if !self.route_exists(crew.location, dest) {
                    return Err(RepairError::NoRoute);
                }
                let stock = &mut self.stocks[crew.skill.index()];
                if stock.free < order.materials {
                    return Err(RepairError::InsufficientMaterials);
                }
                stock.free -= order.materials;
                stock.reserved += order.materials;
                self.orders[oi].state = OrderState::Assigned(crew_id);
                self.crews[ci].busy = Some(id);
            }
            Action::Cancel(id) => {
                let oi = self.order_index(id)?;
                let order = self.orders[oi];
                let OrderState::Assigned(crew_id) = order.state else {
                    return Err(RepairError::InvalidState);
                };
                let ci = self.crew_index(crew_id)?;
                let stock = &mut self.stocks[Skill::of(order.target).index()];
                stock.reserved -= order.materials;
                stock.free += order.materials;
                self.orders[oi].state = OrderState::Reported;
                self.crews[ci].busy = None;
                // A cancelled trip leaves the crew at its last reached node.
                self.crews[ci].transit = None;
                // Completed labor remains credited to this order.
            }
        }
        self.journal.push(Entry { day, action });
        Ok(())
    }

    fn edge_trip(&self, from: RoadNodeId, edge_id: RoadEdgeId) -> Transit {
        let edge = self
            .roads()
            .edges()
            .iter()
            .find(|e| e.id == edge_id)
            .unwrap();
        let to = if edge.a == from { edge.b } else { edge.a };
        let a = self.roads().point(from).unwrap();
        let b = self.roads().point(to).unwrap();
        let metres = u64::from(a.x.abs_diff(b.x)) + u64::from(a.y.abs_diff(b.y));
        let speed = match edge.kind {
            EdgeKind::Corridor => 5,
            EdgeKind::Approach => 2,
        };
        Transit {
            edge: edge_id,
            to,
            remaining: metres.div_ceil(speed),
        }
    }

    fn step(&mut self) {
        let day = self.day();
        for ci in 0..self.crews.len() {
            let mut crew = self.crews[ci];
            let Some(id) = crew.busy else {
                continue;
            };
            let oi = self.order_index(id).unwrap();
            let mut order = self.orders[oi];
            let dest = self.destination(order.target).unwrap();
            let mut budget = crew.daily_seconds;
            while budget > 0 {
                let closed = self.condition().failed_roads();
                if crew.transit.is_none() && crew.location != dest {
                    let route = self
                        .roads()
                        .route(crew.location, dest, TravelMode::ServiceVehicle, &closed)
                        .expect("valid route query");
                    let Some(route) = route else {
                        break;
                    };
                    crew.transit =
                        Some(self.edge_trip(crew.location, *route.edges.last().unwrap()));
                }
                if let Some(mut transit) = crew.transit {
                    if closed.contains(&transit.edge) {
                        break;
                    }
                    let elapsed = budget.min(transit.remaining);
                    budget -= elapsed;
                    transit.remaining -= elapsed;
                    crew.travel_seconds += elapsed;
                    if transit.remaining == 0 {
                        crew.location = transit.to;
                        crew.transit = None;
                    } else {
                        crew.transit = Some(transit);
                    }
                    continue;
                }
                let elapsed = budget.min(order.labor_required - order.labor_done);
                budget -= elapsed;
                order.labor_done += elapsed;
                crew.labor_seconds += elapsed;
                if order.labor_done == order.labor_required {
                    let restored = self
                        .inner
                        .condition
                        .as_mut()
                        .unwrap()
                        .repair(order.target, order.scope);
                    let stock = &mut self.stocks[crew.skill.index()];
                    stock.reserved -= order.materials;
                    stock.used += order.materials;
                    order.state = OrderState::Complete { day, restored };
                    crew.busy = None;
                    break;
                }
            }
            self.crews[ci] = crew;
            self.orders[oi] = order;
        }
        debug_assert!(self.stocks.iter().all(|s| s.balanced()));
    }

    fn advance_physical(&mut self, day: u64) {
        let start = self.day();
        for next in start + 1..=day {
            self.inner.condition.as_mut().unwrap().advance_to(next);
            self.step();
        }
    }

    pub fn apply(&mut self, input: Input) -> Result<(), Reject> {
        if let Input::Advance(days) = input {
            let end = self
                .day()
                .checked_add(days)
                .filter(|&d| d <= MAX_DAYS)
                .ok_or(Reject::Overflow)?;
            // Physical work is processed at each day boundary after the social day.
            while self.day() < end {
                self.inner.apply(Input::Advance(1))?;
                // PhysicalWorld::apply already advanced the condition clock.
                self.step();
            }
            Ok(())
        } else {
            self.inner.apply(input)
        }
    }

    pub fn snapshot(&self) -> Vec<u8> {
        let social = self.inner.social.snapshot();
        let mut bytes = MAGIC.to_vec();
        bytes.extend((social.len() as u64).to_le_bytes());
        bytes.extend(social);
        bytes.extend((self.journal.len() as u16).to_le_bytes());
        for entry in &self.journal {
            bytes.extend(entry.day.to_le_bytes());
            let (tag, a, b, c) = match entry.action {
                Action::Damage(d) => match d.target {
                    Target::Building(id) => (0, d.id, id.0, d.loss),
                    Target::Road(id) => (1, d.id, id.0, d.loss),
                },
                Action::Report(Target::Building(id)) => (2, id.0, 0, 0),
                Action::Report(Target::Road(id)) => (3, id.0, 0, 0),
                Action::Assign(id, crew) => (4, id.0, crew.0, 0),
                Action::Cancel(id) => (5, id.0, 0, 0),
            };
            bytes.push(tag);
            bytes.extend(a.to_le_bytes());
            bytes.extend(b.to_le_bytes());
            bytes.extend(c.to_le_bytes());
        }
        bytes
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        let invalid = Reject::InvalidSnapshot;
        if !bytes.starts_with(MAGIC) {
            return Err(invalid);
        }
        let length = bytes.get(8..16).ok_or(invalid)?;
        let length =
            usize::try_from(u64::from_le_bytes(length.try_into().unwrap())).map_err(|_| invalid)?;
        let end = 16usize.checked_add(length).ok_or(invalid)?;
        let social_bytes = bytes.get(16..end).ok_or(invalid)?;
        if !social_bytes.starts_with(b"ORDSOC06") {
            return Err(invalid);
        }
        let social = SocialWorld::restore(social_bytes)?;
        let tail = bytes.get(end..).ok_or(invalid)?;
        let count = tail.get(..2).ok_or(invalid)?;
        let count = usize::from(u16::from_le_bytes(count.try_into().unwrap()));
        if count > ACTION_LIMIT || tail.len() != 2 + count * RECORD_BYTES {
            return Err(invalid);
        }
        // Reconstruct physical state independently of the authoritative social snapshot.
        let mut world = Self::new(Config::default(), 0)?;
        for row in tail[2..].as_chunks::<RECORD_BYTES>().0 {
            let day = u64::from_le_bytes(row[..8].try_into().unwrap());
            let a = u64::from_le_bytes(row[9..17].try_into().unwrap());
            let b = u64::from_le_bytes(row[17..25].try_into().unwrap());
            let c = u16::from_le_bytes(row[25..27].try_into().unwrap());
            if day < world.day() || day > social.day() {
                return Err(invalid);
            }
            world.advance_physical(day);
            let action = match row[8] {
                0 => Action::Damage(Damage {
                    id: a,
                    target: Target::Building(BuildingId(b)),
                    loss: c,
                }),
                1 => Action::Damage(Damage {
                    id: a,
                    target: Target::Road(RoadEdgeId(b)),
                    loss: c,
                }),
                2 => Action::Report(Target::Building(BuildingId(a))),
                3 => Action::Report(Target::Road(RoadEdgeId(a))),
                4 => Action::Assign(OrderId(a), CrewId(b)),
                5 => Action::Cancel(OrderId(a)),
                _ => return Err(invalid),
            };
            world.apply_action(action).map_err(|_| invalid)?;
        }
        world.advance_physical(social.day());
        world.inner.social = social;
        if world.snapshot() != bytes {
            return Err(invalid);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::buildings::BuildingId;

    fn world() -> RepairWorld {
        RepairWorld::new(Config::default(), 42).unwrap()
    }

    #[test]
    fn finite_materials_skills_and_delayed_completion() {
        let mut w = world();
        let shop = Target::Building(BuildingId(4));
        let home = Target::Building(BuildingId(1));
        let before = w.clone();
        assert_eq!(w.report(shop), Err(RepairError::NoDamage));
        assert_eq!(w, before);
        w.damage(Damage {
            id: 1,
            target: shop,
            loss: 1000,
        })
        .unwrap();
        w.damage(Damage {
            id: 2,
            target: home,
            loss: 1000,
        })
        .unwrap();
        let first = w.report(shop).unwrap();
        let second = w.report(home).unwrap();
        let before = w.clone();
        assert_eq!(w.report(shop), Err(RepairError::DuplicateOrder));
        assert_eq!(w.assign(first, CrewId(2)), Err(RepairError::WrongSkill));
        assert_eq!(w, before);
        w.assign(first, CrewId(1)).unwrap();
        assert_eq!(w.stock(Skill::Building).reserved, 10);
        let before = w.clone();
        assert_eq!(
            w.assign(second, CrewId(3)),
            Err(RepairError::InsufficientMaterials)
        );
        assert_eq!(w.assign(second, CrewId(1)), Err(RepairError::Busy));
        assert_eq!(w, before);
        w.apply(Input::Advance(4)).unwrap();
        assert_eq!(w.condition().condition(shop), Some(0));
        assert!(matches!(w.orders()[0].state, OrderState::Assigned(_)));
        assert!(w.crews()[0].travel_seconds > 0);
        assert!(w.crews()[0].labor_seconds > 0);
        let mut resumed = RepairWorld::restore(&w.snapshot()).unwrap();
        assert_eq!(resumed, w);
        w.apply(Input::Advance(1)).unwrap();
        resumed.apply(Input::Advance(1)).unwrap();
        assert_eq!(w, resumed);
        assert_eq!(w.condition().condition(shop), Some(1000));
        assert_eq!(
            w.orders()[0].state,
            OrderState::Complete {
                day: 5,
                restored: 1000
            }
        );
        assert_eq!(
            w.stock(Skill::Building),
            Stock {
                initial: 12,
                free: 2,
                reserved: 0,
                used: 10
            }
        );
        assert_eq!(
            w.assign(second, CrewId(3)),
            Err(RepairError::InsufficientMaterials)
        );
        assert!(w.stock(Skill::Building).balanced());
    }

    #[test]
    fn inaccessible_routes_cancellation_and_replay() {
        let mut w = world();
        let home = Target::Building(BuildingId(1));
        let graph = w.roads();
        let route = graph
            .route(
                graph.gateway(),
                graph.entrance(BuildingId(1)).unwrap(),
                TravelMode::ServiceVehicle,
                &Default::default(),
            )
            .unwrap()
            .unwrap();
        w.damage(Damage {
            id: 1,
            target: Target::Road(*route.edges.last().unwrap()),
            loss: 1000,
        })
        .unwrap();
        w.damage(Damage {
            id: 2,
            target: home,
            loss: 500,
        })
        .unwrap();
        let order = w.report(home).unwrap();
        let before = w.clone();
        assert_eq!(w.assign(order, CrewId(1)), Err(RepairError::NoRoute));
        assert_eq!(w, before);
        let road = w
            .report(Target::Road(*route.edges.last().unwrap()))
            .unwrap();
        w.assign(road, CrewId(2)).unwrap();
        let reserved = w.stock(Skill::Road).reserved;
        assert!(reserved > 0);
        w.cancel(road).unwrap();
        assert_eq!(w.stock(Skill::Road).reserved, 0);
        assert_eq!(w.stock(Skill::Road).free, 10);
        assert_eq!(w.cancel(road), Err(RepairError::InvalidState));
        w.assign(road, CrewId(2)).unwrap();
        w.apply(Input::Advance(2)).unwrap();
        let bytes = w.snapshot();
        assert_eq!(RepairWorld::restore(&bytes).unwrap(), w);
        let mut corrupt = bytes.clone();
        let last = corrupt.len() - 1;
        corrupt[last] = 1;
        assert!(RepairWorld::restore(&corrupt).is_err());
        assert!(RepairWorld::restore(&bytes[..last]).is_err());
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(RepairWorld::restore(&trailing).is_err());
        let before = w.clone();
        assert!(w.apply(Input::Advance(364)).is_err());
        assert_eq!(w, before);
    }

    #[test]
    fn matched_repair_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut w = RepairWorld::new(config, seed).unwrap();
                        let mut baseline = PhysicalWorld::with_condition(config, seed).unwrap();
                        let g = w.roads();
                        let route = g
                            .route(
                                g.entrance(BuildingId(1)).unwrap(),
                                g.entrance(BuildingId(4)).unwrap(),
                                TravelMode::Walking,
                                &Default::default(),
                            )
                            .unwrap()
                            .unwrap();
                        for day in 1..=days {
                            if shock && (day == 31 || day == 61) {
                                let capacity = if day == 31 { 3 } else { 12 };
                                w.apply(Input::SupplyCapacity(capacity)).unwrap();
                                baseline.apply(Input::SupplyCapacity(capacity)).unwrap();
                            }
                            w.apply(Input::Advance(1)).unwrap();
                            baseline.apply(Input::Advance(1)).unwrap();
                            if shock && day == 31 {
                                let target = Target::Road(route.edges[1]);
                                let damage = Damage {
                                    id: 1,
                                    target,
                                    loss: 1000,
                                };
                                w.damage(damage).unwrap();
                                baseline.damage(damage).unwrap();
                                let order = w.report(target).unwrap();
                                w.assign(order, CrewId(2)).unwrap();
                            }
                            if shock && day == 61 {
                                for (id, building) in [(2, BuildingId(4)), (3, BuildingId(1))] {
                                    let target = Target::Building(building);
                                    let damage = Damage {
                                        id,
                                        target,
                                        loss: 1000,
                                    };
                                    w.damage(damage).unwrap();
                                    baseline.damage(damage).unwrap();
                                    let order = w.report(target).unwrap();
                                    if id == 2 {
                                        w.assign(order, CrewId(1)).unwrap();
                                    } else {
                                        assert_eq!(
                                            w.assign(order, CrewId(3)),
                                            Err(RepairError::InsufficientMaterials)
                                        );
                                    }
                                }
                            }
                            assert_eq!(w.social(), baseline.social());
                            if day == days / 2 {
                                w = RepairWorld::restore(&w.snapshot()).unwrap();
                            }
                        }
                        let bytes = w.snapshot();
                        assert_eq!(RepairWorld::restore(&bytes).unwrap(), w);
                        assert!(w.stock(Skill::Building).balanced());
                        assert!(w.stock(Skill::Road).balanced());
                        let completed = w
                            .orders()
                            .iter()
                            .filter(|o| matches!(o.state, OrderState::Complete { .. }))
                            .count();
                        let pending = w.orders().len() - completed;
                        assert_eq!((completed, pending), if shock { (2, 1) } else { (0, 0) });
                        let work: u64 = w.crews().iter().map(|c| c.labor_seconds).sum();
                        let credited: u64 = w.orders().iter().map(|o| o.labor_done).sum();
                        assert_eq!(work, credited);
                        for c in w.crews() {
                            assert!(c.travel_seconds + c.labor_seconds <= days * c.daily_seconds);
                        }
                        println!("P06_ROW seed={seed} reserve={reserve} days={days} shock={shock} orders={} completed={completed} pending={pending} building_used={} road_used={} labor_s={work} travel_s={} snapshot_bytes={} prior_equal=true replay_equal=true",
                            w.orders().len(), w.stock(Skill::Building).used, w.stock(Skill::Road).used,
                            w.crews().iter().map(|c| c.travel_seconds).sum::<u64>(), bytes.len());
                    }
                }
            }
        }
    }

    #[test]
    fn chunking_and_capacity_rejection() {
        let mut a = world();
        let target = Target::Building(BuildingId(4));
        a.damage(Damage {
            id: 1,
            target,
            loss: 500,
        })
        .unwrap();
        let order = a.report(target).unwrap();
        a.assign(order, CrewId(1)).unwrap();
        let mut b = a.clone();
        for _ in 0..30 {
            a.apply(Input::Advance(1)).unwrap();
        }
        b.apply(Input::Advance(30)).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(RepairWorld::restore(&a.snapshot()).unwrap(), a);
        let before = a.clone();
        assert_eq!(
            a.damage(Damage {
                id: 1,
                target,
                loss: 1
            }),
            Err(RepairError::Damage(DamageError::InvalidId))
        );
        assert_eq!(a, before);
    }
}
