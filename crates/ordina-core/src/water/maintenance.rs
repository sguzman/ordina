//! WA07: reported faults, qualified crews and finite repair resources.
use super::{Kind, NodeId, PipeId, WaterTopology};
use crate::physical::roads::{RoadEdgeId, RoadGraph, TravelMode};
use crate::physical::Topology;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    Pipe(PipeId),
    Plant(NodeId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Skill {
    Pipe,
    Plant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Unreported,
    Reported,
    Assigned,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub status: Status,
    pub travel_seconds: u64,
    pub labor_seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stock {
    pub initial: u64,
    pub free: u64,
    pub reserved: u64,
    pub used: u64,
}

impl Stock {
    pub fn balanced(self) -> bool {
        u128::from(self.initial)
            == u128::from(self.free) + u128::from(self.reserved) + u128::from(self.used)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Target,
    State,
    Access,
    Busy,
    Parts,
    Hours,
    Capacity,
    Overflow,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Fault(Target),
    Report(Target),
    Assign {
        target: Target,
        closed_roads: BTreeSet<RoadEdgeId>,
    },
    Advance(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maintenance {
    topology: WaterTopology,
    sites: Topology,
    roads: RoadGraph,
    priorities: BTreeMap<Target, u8>,
    orders: BTreeMap<Target, Order>,
    crews: BTreeMap<Skill, Target>,
    stocks: BTreeMap<Skill, Stock>,
    opening: BTreeMap<Skill, u64>,
    history: Vec<Command>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    genesis: Maintenance,
    commands: Vec<Command>,
}

impl Maintenance {
    pub fn new(
        topology: &WaterTopology,
        sites: &Topology,
        roads: &RoadGraph,
        priorities: BTreeMap<Target, u8>,
        parts: BTreeMap<Skill, u64>,
    ) -> Result<Self, Error> {
        if parts.keys().copied().ne([Skill::Pipe, Skill::Plant]) {
            return Err(Error::Parts);
        }
        let stocks = parts
            .iter()
            .map(|(&s, &v)| {
                (
                    s,
                    Stock {
                        initial: v,
                        free: v,
                        reserved: 0,
                        used: 0,
                    },
                )
            })
            .collect();
        let world = Self {
            topology: topology.clone(),
            sites: sites.clone(),
            roads: roads.clone(),
            priorities,
            orders: BTreeMap::new(),
            crews: BTreeMap::new(),
            stocks,
            opening: parts,
            history: Vec::new(),
        };
        if world.priorities.keys().any(|&t| world.job(t).is_err()) {
            return Err(Error::Target);
        }
        Ok(world)
    }

    // Site, skill, material units and on-site labor seconds.
    fn job(&self, target: Target) -> Result<(crate::physical::AssetId, Skill, u64, u64), Error> {
        let inv = self.topology.inventory();
        match target {
            Target::Pipe(id) => {
                let p = inv.pipes.iter().find(|p| p.id == id).ok_or(Error::Target)?;
                let n = inv
                    .nodes
                    .iter()
                    .find(|n| n.id == p.to)
                    .ok_or(Error::Target)?;
                Ok((n.site, Skill::Pipe, 1, 7200))
            }
            Target::Plant(id) => {
                let n = inv.nodes.iter().find(|n| n.id == id).ok_or(Error::Target)?;
                if !matches!(
                    n.kind,
                    Kind::Source { .. }
                        | Kind::Treatment { .. }
                        | Kind::Tank { .. }
                        | Kind::Pump { .. }
                        | Kind::Outfall { .. }
                ) {
                    return Err(Error::Target);
                }
                Ok((n.site, Skill::Plant, 3, 14400))
            }
        }
    }

    pub(super) fn matches(&self, topology: &WaterTopology) -> bool {
        &self.topology == topology
    }

    pub fn stock(&self, skill: Skill) -> Stock {
        self.stocks[&skill]
    }
    pub fn orders(&self) -> &BTreeMap<Target, Order> {
        &self.orders
    }

    pub fn available(&self, target: Target) -> bool {
        self.job(target).is_ok()
            && self
                .orders
                .get(&target)
                .is_none_or(|o| o.status == Status::Complete)
    }

    /// Isolate failed pipes and every pipe adjacent to a failed plant.
    pub fn isolated(&self) -> BTreeSet<PipeId> {
        let failed: BTreeSet<_> = self
            .orders
            .iter()
            .filter(|(_, o)| o.status != Status::Complete)
            .map(|(&t, _)| t)
            .collect();
        self.topology
            .inventory()
            .pipes
            .iter()
            .filter(|p| {
                failed.contains(&Target::Pipe(p.id))
                    || failed.contains(&Target::Plant(p.from))
                    || failed.contains(&Target::Plant(p.to))
            })
            .map(|p| p.id)
            .collect()
    }

    fn travel(&self, target: Target, closed: &BTreeSet<RoadEdgeId>) -> Result<u64, Error> {
        let (site, _, _, _) = self.job(target)?;
        let anchor = self.sites.asset(site).ok_or(Error::Access)?.anchor;
        let node = self
            .roads
            .nodes()
            .iter()
            .min_by_key(|n| {
                (
                    u64::from(n.point.x.abs_diff(anchor.x))
                        + u64::from(n.point.y.abs_diff(anchor.y)),
                    n.id,
                )
            })
            .ok_or(Error::Access)?;
        let connector =
            u64::from(node.point.x.abs_diff(anchor.x)) + u64::from(node.point.y.abs_diff(anchor.y));
        let route = self
            .roads
            .route(
                self.roads.gateway(),
                node.id,
                TravelMode::ServiceVehicle,
                closed,
            )
            .map_err(|_| Error::Access)?
            .ok_or(Error::Access)?;
        route
            .seconds
            .checked_add(connector)
            .and_then(|v| v.checked_mul(2))
            .ok_or(Error::Overflow)
    }

    /// Dispatch the highest-priority reachable reported job for this skill.
    pub fn next(&self, skill: Skill, closed: &BTreeSet<RoadEdgeId>) -> Option<Target> {
        if self.crews.contains_key(&skill) {
            return None;
        }
        self.orders
            .iter()
            .filter(|(&t, o)| {
                o.status == Status::Reported
                    && self
                        .job(t)
                        .is_ok_and(|(_, s, parts, _)| s == skill && parts <= self.stock(skill).free)
                    && self.travel(t, closed).is_ok()
            })
            .min_by_key(|(&t, _)| (self.priorities.get(&t).copied().unwrap_or(u8::MAX), t))
            .map(|(&t, _)| t)
    }

    pub fn apply(&mut self, cmd: Command) -> Result<(), Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        let mut next = self.clone();
        match &cmd {
            Command::Fault(t) => {
                let (_, _, _, labor) = next.job(*t)?;
                if next
                    .orders
                    .get(t)
                    .is_some_and(|o| o.status != Status::Complete)
                {
                    return Err(Error::State);
                }
                next.orders.insert(
                    *t,
                    Order {
                        status: Status::Unreported,
                        travel_seconds: 0,
                        labor_seconds: labor,
                    },
                );
            }
            Command::Report(t) => {
                let o = next.orders.get_mut(t).ok_or(Error::Target)?;
                if o.status != Status::Unreported {
                    return Err(Error::State);
                }
                o.status = Status::Reported;
            }
            Command::Assign {
                target,
                closed_roads,
            } => {
                let (_, skill, parts, _) = next.job(*target)?;
                if next.crews.contains_key(&skill) {
                    return Err(Error::Busy);
                }
                if next.next(skill, closed_roads) != Some(*target) {
                    return Err(Error::State);
                }
                let travel = next.travel(*target, closed_roads)?;
                let stock = next.stocks.get_mut(&skill).ok_or(Error::Parts)?;
                stock.free = stock.free.checked_sub(parts).ok_or(Error::Parts)?;
                stock.reserved += parts;
                next.crews.insert(skill, *target);
                let order = next.orders.get_mut(target).ok_or(Error::Target)?;
                order.status = Status::Assigned;
                order.travel_seconds = travel;
            }
            Command::Advance(hours) => {
                if !(1..=24).contains(hours) {
                    return Err(Error::Hours);
                }
                let crews: Vec<_> = next.crews.iter().map(|(&s, &t)| (s, t)).collect();
                for (skill, target) in crews {
                    let (_, _, parts, _) = next.job(target)?;
                    let order = next.orders.get_mut(&target).ok_or(Error::Target)?;
                    let budget = u64::from(*hours) * 3600;
                    let travel = budget.min(order.travel_seconds);
                    order.travel_seconds -= travel;
                    order.labor_seconds = order.labor_seconds.saturating_sub(budget - travel);
                    if order.travel_seconds == 0 && order.labor_seconds == 0 {
                        order.status = Status::Complete;
                        let stock = next.stocks.get_mut(&skill).ok_or(Error::Parts)?;
                        stock.reserved -= parts;
                        stock.used += parts;
                        next.crews.remove(&skill);
                    }
                }
            }
        }
        next.history.push(cmd);
        *self = next;
        Ok(())
    }

    pub fn snapshot(&self) -> Snapshot {
        let mut genesis = self.clone();
        genesis.orders.clear();
        genesis.crews.clear();
        genesis.history.clear();
        genesis.stocks = genesis
            .opening
            .iter()
            .map(|(&s, &v)| {
                (
                    s,
                    Stock {
                        initial: v,
                        free: v,
                        reserved: 0,
                        used: 0,
                    },
                )
            })
            .collect();
        Snapshot {
            version: 1,
            genesis,
            commands: self.history.clone(),
        }
    }

    pub fn restore(snapshot: &Snapshot) -> Result<Self, Error> {
        if snapshot.version != 1 || snapshot.commands.len() > LIMIT {
            return Err(Error::Snapshot);
        }
        let mut world = snapshot.genesis.clone();
        for cmd in &snapshot.commands {
            world.apply(cmd.clone()).map_err(|_| Error::Snapshot)?;
        }
        if world.snapshot() != *snapshot {
            return Err(Error::Snapshot);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister};

    fn fixture() -> (WaterTopology, Topology, RoadGraph, Maintenance) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let roads = RoadGraph::fixture(&sites, &buildings);
        let water = WaterTopology::fixture(&sites, &buildings).unwrap();
        let priorities =
            BTreeMap::from([(Target::Pipe(PipeId(10)), 2), (Target::Pipe(PipeId(12)), 1)]);
        let world = Maintenance::new(
            &water,
            &sites,
            &roads,
            priorities,
            BTreeMap::from([(Skill::Pipe, 1), (Skill::Plant, 3)]),
        )
        .unwrap();
        (water, sites, roads, world)
    }

    #[test]
    fn scarce_parts_priority_and_restoration() {
        let (_, _, _, mut world) = fixture();
        let a = Target::Pipe(PipeId(10));
        let b = Target::Pipe(PipeId(12));
        for target in [a, b] {
            world.apply(Command::Fault(target)).unwrap();
            world.apply(Command::Report(target)).unwrap();
        }
        assert!(world.isolated().contains(&PipeId(12)));
        assert_eq!(world.next(Skill::Pipe, &BTreeSet::new()), Some(b));
        world
            .apply(Command::Assign {
                target: b,
                closed_roads: BTreeSet::new(),
            })
            .unwrap();
        assert_eq!(world.stock(Skill::Pipe).reserved, 1);
        world.apply(Command::Advance(24)).unwrap();
        assert!(world.available(b));
        assert!(!world.available(a));
        assert!(world.stock(Skill::Pipe).balanced());
        assert_eq!(world.next(Skill::Pipe, &BTreeSet::new()), None);
        assert_eq!(Maintenance::restore(&world.snapshot()).unwrap(), world);
    }

    #[test]
    fn matched_maintenance_evidence() {
        for parts in [0, 1, 3] {
            for hours in [1, 24] {
                let (_, _, _, mut world) = fixture();
                world.opening.insert(Skill::Pipe, parts);
                world.stocks.insert(
                    Skill::Pipe,
                    Stock {
                        initial: parts,
                        free: parts,
                        reserved: 0,
                        used: 0,
                    },
                );
                let target = Target::Pipe(PipeId(10));
                world.apply(Command::Fault(target)).unwrap();
                world.apply(Command::Report(target)).unwrap();
                if world.next(Skill::Pipe, &BTreeSet::new()).is_some() {
                    world
                        .apply(Command::Assign {
                            target,
                            closed_roads: BTreeSet::new(),
                        })
                        .unwrap();
                }
                world.apply(Command::Advance(hours)).unwrap();
                assert!(world.stock(Skill::Pipe).balanced());
                assert_eq!(Maintenance::restore(&world.snapshot()).unwrap(), world);
                println!("WA07_ROW parts={parts} hours={hours} status={:?} free={} used={} balanced=true replay_equal=true",
                    world.orders()[&target].status, world.stock(Skill::Pipe).free, world.stock(Skill::Pipe).used);
            }
        }
    }
}
