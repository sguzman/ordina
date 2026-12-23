//! EL06: finite electrical repair crews and spare parts.
use super::protection::{ProtectionError, ProtectionWorld};
use super::{ElectricalTopology, Protected, ProtectionId};
use crate::physical::roads::{RoadGraph, TravelMode};
use crate::physical::Topology;
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;
const MAGIC: &[u8; 8] = b"ORDELM06";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skill {
    Line,
    Transformer,
}

impl Skill {
    fn index(self) -> usize {
        match self {
            Self::Line => 0,
            Self::Transformer => 1,
        }
    }
    fn parts(self) -> u64 {
        match self {
            Self::Line => 1,
            Self::Transformer => 3,
        }
    }
    fn labor(self) -> u64 {
        match self {
            Self::Line => 7200,
            Self::Transformer => 14400,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Reported,
    Assigned,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub device: ProtectionId,
    pub skill: Skill,
    pub travel_left: u64,
    pub labor_left: u64,
    pub status: Status,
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
    Topology,
    NoAccess,
    Unknown,
    InvalidState,
    Busy,
    Parts,
    Hours,
    Capacity,
    Overflow,
    Snapshot,
    Protection(ProtectionError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Fault(ProtectionId),
    Report(ProtectionId),
    Assign(ProtectionId),
    Advance(u8),
    Reset(ProtectionId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maintenance {
    protection: ProtectionWorld,
    binding: Vec<u8>,
    jobs: BTreeMap<ProtectionId, (Skill, u64)>,
    orders: BTreeMap<ProtectionId, Order>,
    crews: [Option<ProtectionId>; 2],
    stocks: [Stock; 2],
    journal: Vec<Command>,
}

impl Maintenance {
    /// Each qualified crew makes a round trip from the road gateway.
    /// Site connectors use a conservative one metre per second.
    pub fn new(
        grid: &ElectricalTopology,
        sites: &Topology,
        roads: &RoadGraph,
    ) -> Result<Self, Error> {
        let inv = grid.inventory();
        let mut jobs = BTreeMap::new();
        for device in &inv.protection {
            let (skill, bus) = match device.target {
                Protected::Line(id) => (
                    Skill::Line,
                    inv.lines
                        .iter()
                        .find(|l| l.id == id)
                        .ok_or(Error::Topology)?
                        .b,
                ),
                Protected::Transformer(id) => (
                    Skill::Transformer,
                    inv.transformers
                        .iter()
                        .find(|t| t.id == id)
                        .ok_or(Error::Topology)?
                        .b,
                ),
            };
            let site = inv
                .buses
                .iter()
                .find(|b| b.id == bus)
                .ok_or(Error::Topology)?
                .site;
            let anchor = sites.asset(site).ok_or(Error::Topology)?.anchor;
            let node = roads
                .nodes()
                .iter()
                .min_by_key(|n| {
                    (
                        u64::from(n.point.x.abs_diff(anchor.x))
                            + u64::from(n.point.y.abs_diff(anchor.y)),
                        n.id,
                    )
                })
                .ok_or(Error::NoAccess)?;
            let connector = u64::from(node.point.x.abs_diff(anchor.x))
                + u64::from(node.point.y.abs_diff(anchor.y));
            let route = roads
                .route(
                    roads.gateway(),
                    node.id,
                    TravelMode::ServiceVehicle,
                    &BTreeSet::new(),
                )
                .map_err(|_| Error::NoAccess)?
                .ok_or(Error::NoAccess)?;
            let trip = route
                .seconds
                .checked_add(connector)
                .and_then(|v| v.checked_mul(2))
                .ok_or(Error::Overflow)?;
            jobs.insert(device.id, (skill, trip));
        }
        let stock = |initial| Stock {
            initial,
            free: initial,
            reserved: 0,
            used: 0,
        };
        let protection = ProtectionWorld::new(grid);
        let binding = protection.snapshot();
        Ok(Self {
            protection,
            binding,
            jobs,
            orders: BTreeMap::new(),
            crews: [None; 2],
            stocks: [stock(6), stock(4)],
            journal: Vec::new(),
        })
    }

    pub fn protection(&self) -> &ProtectionWorld {
        &self.protection
    }
    pub fn orders(&self) -> &BTreeMap<ProtectionId, Order> {
        &self.orders
    }
    pub fn stock(&self, skill: Skill) -> Stock {
        self.stocks[skill.index()]
    }

    pub fn fault(&mut self, id: ProtectionId) -> Result<(), Error> {
        self.apply(Command::Fault(id))
    }
    pub fn report(&mut self, id: ProtectionId) -> Result<(), Error> {
        self.apply(Command::Report(id))
    }
    pub fn assign(&mut self, id: ProtectionId) -> Result<(), Error> {
        self.apply(Command::Assign(id))
    }
    pub fn advance(&mut self, hours: u8) -> Result<(), Error> {
        self.apply(Command::Advance(hours))
    }
    pub fn reset(&mut self, id: ProtectionId) -> Result<(), Error> {
        self.apply(Command::Reset(id))
    }

    fn apply(&mut self, cmd: Command) -> Result<(), Error> {
        if self.journal.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        let mut next = self.clone();
        match cmd {
            Command::Fault(id) => {
                if next
                    .orders
                    .get(&id)
                    .is_some_and(|o| o.status != Status::Complete)
                {
                    return Err(Error::InvalidState);
                }
                next.protection.fault(id).map_err(Error::Protection)?;
            }
            Command::Report(id) => {
                let state = next.protection.state(id).ok_or(Error::Unknown)?;
                if !state.fault_present
                    || next
                        .orders
                        .get(&id)
                        .is_some_and(|o| o.status != Status::Complete)
                {
                    return Err(Error::InvalidState);
                }
                let &(skill, travel) = next.jobs.get(&id).ok_or(Error::Unknown)?;
                next.orders.insert(
                    id,
                    Order {
                        device: id,
                        skill,
                        travel_left: travel,
                        labor_left: skill.labor(),
                        status: Status::Reported,
                    },
                );
            }
            Command::Assign(id) => {
                let order = next.orders.get_mut(&id).ok_or(Error::Unknown)?;
                if order.status != Status::Reported {
                    return Err(Error::InvalidState);
                }
                let i = order.skill.index();
                if next.crews[i].is_some() {
                    return Err(Error::Busy);
                }
                let stock = &mut next.stocks[i];
                let parts = order.skill.parts();
                if stock.free < parts {
                    return Err(Error::Parts);
                }
                stock.free -= parts;
                stock.reserved += parts;
                next.crews[i] = Some(id);
                order.status = Status::Assigned;
            }
            Command::Advance(hours) => {
                if !(1..=24).contains(&hours) {
                    return Err(Error::Hours);
                }
                next.protection
                    .observe(hours, BTreeMap::new())
                    .map_err(Error::Protection)?;
                for i in 0..next.crews.len() {
                    if let Some(id) = next.crews[i] {
                        let order = next.orders.get_mut(&id).ok_or(Error::Unknown)?;
                        let budget = u64::from(hours) * 1800;
                        let travel = budget.min(order.travel_left);
                        order.travel_left -= travel;
                        order.labor_left = order.labor_left.saturating_sub(budget - travel);
                        if order.travel_left == 0 && order.labor_left == 0 {
                            let parts = order.skill.parts();
                            next.protection.clear_fault(id).map_err(Error::Protection)?;
                            next.stocks[i].reserved -= parts;
                            next.stocks[i].used += parts;
                            next.crews[i] = None;
                            order.status = Status::Complete;
                        }
                    }
                }
            }
            Command::Reset(id) => {
                next.protection.reset(id).map_err(Error::Protection)?;
            }
        }
        next.journal.push(cmd);
        *self = next;
        Ok(())
    }

    /// Replay commands against the same installed topology and travel costs.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        bytes.extend((self.jobs.len() as u64).to_le_bytes());
        bytes.extend((self.binding.len() as u64).to_le_bytes());
        bytes.extend(&self.binding);
        for (id, (skill, trip)) in &self.jobs {
            bytes.extend(id.0.to_le_bytes());
            bytes.push(skill.index() as u8);
            bytes.extend(trip.to_le_bytes());
        }
        bytes.extend((self.journal.len() as u64).to_le_bytes());
        for cmd in &self.journal {
            let (tag, value) = match *cmd {
                Command::Fault(id) => (0, id.0),
                Command::Report(id) => (1, id.0),
                Command::Assign(id) => (2, id.0),
                Command::Advance(h) => (3, u64::from(h)),
                Command::Reset(id) => (4, id.0),
            };
            bytes.push(tag);
            bytes.extend(value.to_le_bytes());
        }
        bytes
    }

    pub fn restore(
        grid: &ElectricalTopology,
        sites: &Topology,
        roads: &RoadGraph,
        bytes: &[u8],
    ) -> Result<Self, Error> {
        let mut world = Self::new(grid, sites, roads)?;
        let header = world.snapshot();
        let prefix = header.len() - 8;
        if bytes.get(..prefix) != Some(&header[..prefix]) {
            return Err(Error::Snapshot);
        }
        let count = bytes.get(prefix..prefix + 8).ok_or(Error::Snapshot)?;
        let count = u64::from_le_bytes(count.try_into().unwrap());
        if count > LIMIT as u64 || bytes.len() != prefix + 8 + count as usize * 9 {
            return Err(Error::Snapshot);
        }
        for row in bytes[prefix + 8..].as_chunks::<9>().0 {
            let value = u64::from_le_bytes(row[1..].try_into().unwrap());
            let id = ProtectionId(value);
            let cmd = match row[0] {
                0 => Command::Fault(id),
                1 => Command::Report(id),
                2 => Command::Assign(id),
                3 => Command::Advance(u8::try_from(value).map_err(|_| Error::Snapshot)?),
                4 => Command::Reset(id),
                _ => return Err(Error::Snapshot),
            };
            world.apply(cmd).map_err(|_| Error::Snapshot)?;
        }
        if world.snapshot() != bytes {
            return Err(Error::Snapshot);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::PhysicalWorld;
    use crate::regional::Config;

    fn fixture() -> (ElectricalTopology, PhysicalWorld) {
        let physical = PhysicalWorld::with_roads(Config::default(), 42).unwrap();
        let grid = ElectricalTopology::fixture(physical.topology(), physical.buildings().unwrap())
            .unwrap();
        (grid, physical)
    }

    #[test]
    fn repair_requires_parts_time_and_reset() {
        let (grid, physical) = fixture();
        let roads = physical.roads().unwrap();
        let mut m = Maintenance::new(&grid, physical.topology(), roads).unwrap();
        let id = ProtectionId(100);
        m.fault(id).unwrap();
        m.report(id).unwrap();
        m.assign(id).unwrap();
        assert_eq!(m.stock(Skill::Transformer).reserved, 3);
        m.advance(1).unwrap();
        assert!(m.protection().state(id).unwrap().fault_present);
        let saved = m.snapshot();
        let mut resumed = Maintenance::restore(&grid, physical.topology(), roads, &saved).unwrap();
        m.advance(24).unwrap();
        resumed.advance(24).unwrap();
        assert_eq!(m, resumed);
        assert_eq!(m.orders()[&id].status, Status::Complete);
        assert_eq!(m.stock(Skill::Transformer).used, 3);
        assert!(m.stock(Skill::Transformer).balanced());
        assert!(m.protection().state(id).unwrap().open);
        m.reset(id).unwrap();
        m.fault(id).unwrap();
        m.report(id).unwrap();
        let before = m.clone();
        assert_eq!(m.assign(id), Err(Error::Parts));
        assert_eq!(m, before);
        let mut corrupt = saved;
        corrupt.push(0);
        assert_eq!(
            Maintenance::restore(&grid, physical.topology(), roads, &corrupt),
            Err(Error::Snapshot)
        );
    }

    #[test]
    fn matched_maintenance_evidence() {
        let (grid, physical) = fixture();
        let roads = physical.roads().unwrap();
        for hours in [1, 6, 24] {
            for id in [1, 2, 3, 100] {
                for assigned in [false, true] {
                    let mut m = Maintenance::new(&grid, physical.topology(), roads).unwrap();
                    let device = ProtectionId(id);
                    m.fault(device).unwrap();
                    m.report(device).unwrap();
                    if assigned {
                        m.assign(device).unwrap();
                    }
                    m.advance(hours).unwrap();
                    assert!(m.stock(Skill::Line).balanced());
                    assert!(m.stock(Skill::Transformer).balanced());
                    assert_eq!(
                        Maintenance::restore(&grid, physical.topology(), roads, &m.snapshot())
                            .unwrap(),
                        m
                    );
                    let order = m.orders()[&device];
                    println!("EL06_ROW hours={hours} device={id} assigned={assigned} travel_left={} labor_left={} complete={} fault={} balanced=true replay_equal=true",
                        order.travel_left, order.labor_left, order.status == Status::Complete,
                        m.protection().state(device).unwrap().fault_present);
                }
            }
        }
    }
}
