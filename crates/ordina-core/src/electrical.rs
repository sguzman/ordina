//! EL01: provisional electrical topology. Connectivity alone does not supply power.
use crate::physical::buildings::{BuildingRegister, PortId, Utility};
use crate::physical::{AssetId, Topology};
use std::collections::{BTreeSet, VecDeque};

pub mod dispatch;
pub mod flow;
pub mod maintenance;
pub mod protection;
pub mod service;
pub mod tariff;

#[cfg(test)]
mod review;

const LIMIT: usize = 256;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(pub u64);
    };
}
id_type!(BusId);
id_type!(SourceId);
id_type!(LineId);
id_type!(TransformerId);
id_type!(StorageId);
id_type!(ProtectionId);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bus {
    pub id: BusId,
    pub site: AssetId,
    pub volts: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    Generator,
    Import,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub id: SourceId,
    pub bus: BusId,
    pub kind: SourceKind,
    pub max_watts: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub id: LineId,
    pub a: BusId,
    pub b: BusId,
    pub max_watts: u64,
    pub resistance_milliohms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transformer {
    pub id: TransformerId,
    pub a: BusId,
    pub b: BusId,
    pub max_watts: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Storage {
    pub id: StorageId,
    pub bus: BusId,
    pub capacity_wh: u64,
    pub max_charge_watts: u64,
    pub max_discharge_watts: u64,
    pub efficiency_permille: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Protected {
    Line(LineId),
    Transformer(TransformerId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Protection {
    pub id: ProtectionId,
    pub target: Protected,
    pub trip_watts: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connection {
    pub port: PortId,
    pub bus: BusId,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventory {
    pub buses: Vec<Bus>,
    pub sources: Vec<Source>,
    pub lines: Vec<Line>,
    pub transformers: Vec<Transformer>,
    pub storage: Vec<Storage>,
    pub protection: Vec<Protection>,
    pub connections: Vec<Connection>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElectricalError {
    Capacity,
    InvalidId,
    UnknownSite,
    UnknownBus,
    InvalidEquipment,
    VoltageMismatch,
    UnknownProtectionTarget,
    DuplicateProtection,
    InvalidPort,
    DuplicatePort,
    MissingPort,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElectricalTopology {
    inventory: Inventory,
}

fn valid_ids(ids: impl Iterator<Item = u64>) -> bool {
    let mut previous = 0;
    for id in ids {
        if id <= previous {
            return false;
        }
        previous = id;
    }
    true
}

impl ElectricalTopology {
    pub fn new(
        sites: &Topology,
        buildings: &BuildingRegister,
        mut inventory: Inventory,
    ) -> Result<Self, ElectricalError> {
        let lengths = [
            inventory.buses.len(),
            inventory.sources.len(),
            inventory.lines.len(),
            inventory.transformers.len(),
            inventory.storage.len(),
            inventory.protection.len(),
            inventory.connections.len(),
        ];
        if lengths.into_iter().any(|n| n > LIMIT) {
            return Err(ElectricalError::Capacity);
        }
        inventory.buses.sort_by_key(|v| v.id);
        inventory.sources.sort_by_key(|v| v.id);
        inventory.lines.sort_by_key(|v| v.id);
        inventory.transformers.sort_by_key(|v| v.id);
        inventory.storage.sort_by_key(|v| v.id);
        inventory.protection.sort_by_key(|v| v.id);
        inventory.connections.sort_by_key(|v| v.port);
        if !valid_ids(inventory.buses.iter().map(|v| v.id.0))
            || !valid_ids(inventory.sources.iter().map(|v| v.id.0))
            || !valid_ids(inventory.lines.iter().map(|v| v.id.0))
            || !valid_ids(inventory.transformers.iter().map(|v| v.id.0))
            || !valid_ids(inventory.storage.iter().map(|v| v.id.0))
            || !valid_ids(inventory.protection.iter().map(|v| v.id.0))
        {
            return Err(ElectricalError::InvalidId);
        }
        let bus = |id: BusId| {
            inventory
                .buses
                .iter()
                .find(|b| b.id == id)
                .ok_or(ElectricalError::UnknownBus)
        };
        for b in &inventory.buses {
            if sites.asset(b.site).is_none() {
                return Err(ElectricalError::UnknownSite);
            }
            if b.volts == 0 {
                return Err(ElectricalError::InvalidEquipment);
            }
        }
        for source in &inventory.sources {
            bus(source.bus)?;
            if source.max_watts == 0 {
                return Err(ElectricalError::InvalidEquipment);
            }
        }
        for line in &inventory.lines {
            let a = bus(line.a)?;
            let b = bus(line.b)?;
            if a.id == b.id || line.max_watts == 0 || line.resistance_milliohms == 0 {
                return Err(ElectricalError::InvalidEquipment);
            }
            if a.volts != b.volts {
                return Err(ElectricalError::VoltageMismatch);
            }
        }
        for transformer in &inventory.transformers {
            let a = bus(transformer.a)?;
            let b = bus(transformer.b)?;
            if a.id == b.id || transformer.max_watts == 0 {
                return Err(ElectricalError::InvalidEquipment);
            }
            if a.volts == b.volts {
                return Err(ElectricalError::VoltageMismatch);
            }
        }
        for storage in &inventory.storage {
            bus(storage.bus)?;
            if storage.capacity_wh == 0
                || storage.max_charge_watts == 0
                || storage.max_discharge_watts == 0
                || !(1..=1000).contains(&storage.efficiency_permille)
            {
                return Err(ElectricalError::InvalidEquipment);
            }
        }
        let mut protected = BTreeSet::new();
        for device in &inventory.protection {
            let exists = match device.target {
                Protected::Line(id) => inventory.lines.iter().any(|v| v.id == id),
                Protected::Transformer(id) => inventory.transformers.iter().any(|v| v.id == id),
            };
            if !exists {
                return Err(ElectricalError::UnknownProtectionTarget);
            }
            if !protected.insert(device.target) {
                return Err(ElectricalError::DuplicateProtection);
            }
            if device.trip_watts == 0 {
                return Err(ElectricalError::InvalidEquipment);
            }
        }
        let mut ports = BTreeSet::new();
        for connection in &inventory.connections {
            let b = bus(connection.bus)?;
            let port = buildings
                .ports()
                .iter()
                .find(|p| p.id == connection.port)
                .ok_or(ElectricalError::InvalidPort)?;
            if port.utility != Utility::Electricity {
                return Err(ElectricalError::InvalidPort);
            }
            let building = buildings
                .building(port.building)
                .ok_or(ElectricalError::InvalidPort)?;
            if building.site != b.site {
                return Err(ElectricalError::InvalidPort);
            }
            if !ports.insert(connection.port) {
                return Err(ElectricalError::DuplicatePort);
            }
        }
        if buildings
            .ports()
            .iter()
            .any(|p| p.utility == Utility::Electricity && !ports.contains(&p.id))
        {
            return Err(ElectricalError::MissingPort);
        }
        Ok(Self { inventory })
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    /// Undirected physical connectivity, ignoring operating state and capacity.
    pub fn reachable(&self, from: BusId, to: BusId) -> Option<bool> {
        let inv = &self.inventory;
        if !inv.buses.iter().any(|b| b.id == from) || !inv.buses.iter().any(|b| b.id == to) {
            return None;
        }
        let mut seen = BTreeSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(bus) = queue.pop_front() {
            if bus == to {
                return Some(true);
            }
            let edges = inv
                .lines
                .iter()
                .map(|l| (l.a, l.b))
                .chain(inv.transformers.iter().map(|t| (t.a, t.b)));
            for (a, b) in edges {
                let next = if a == bus {
                    b
                } else if b == bus {
                    a
                } else {
                    continue;
                };
                if seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        Some(false)
    }

    /// Stable little-endian inventory encoding for comparisons and future envelopes.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        fn word(out: &mut Vec<u8>, value: u64) {
            out.extend(value.to_le_bytes());
        }
        let i = &self.inventory;
        let mut out = b"ORDELT01".to_vec();
        word(&mut out, i.buses.len() as u64);
        for b in &i.buses {
            word(&mut out, b.id.0);
            word(&mut out, b.site.0);
            word(&mut out, u64::from(b.volts));
        }
        word(&mut out, i.sources.len() as u64);
        for s in &i.sources {
            word(&mut out, s.id.0);
            word(&mut out, s.bus.0);
            word(
                &mut out,
                match s.kind {
                    SourceKind::Generator => 0,
                    SourceKind::Import => 1,
                },
            );
            word(&mut out, s.max_watts);
        }
        word(&mut out, i.lines.len() as u64);
        for l in &i.lines {
            for value in [l.id.0, l.a.0, l.b.0, l.max_watts, l.resistance_milliohms] {
                word(&mut out, value);
            }
        }
        word(&mut out, i.transformers.len() as u64);
        for t in &i.transformers {
            for value in [t.id.0, t.a.0, t.b.0, t.max_watts] {
                word(&mut out, value);
            }
        }
        word(&mut out, i.storage.len() as u64);
        for s in &i.storage {
            for value in [
                s.id.0,
                s.bus.0,
                s.capacity_wh,
                s.max_charge_watts,
                s.max_discharge_watts,
                u64::from(s.efficiency_permille),
            ] {
                word(&mut out, value);
            }
        }
        word(&mut out, i.protection.len() as u64);
        for p in &i.protection {
            let (tag, id) = match p.target {
                Protected::Line(id) => (0, id.0),
                Protected::Transformer(id) => (1, id.0),
            };
            for value in [p.id.0, tag, id, p.trip_watts] {
                word(&mut out, value);
            }
        }
        word(&mut out, i.connections.len() as u64);
        for c in &i.connections {
            word(&mut out, c.port.0);
            word(&mut out, c.bus.0);
        }
        out
    }

    pub fn fixture(
        sites: &Topology,
        buildings: &BuildingRegister,
    ) -> Result<Self, ElectricalError> {
        let mut inv = Inventory::default();
        for (id, volts) in [(1, 12_000), (2, 12_000), (3, 240)] {
            inv.buses.push(Bus {
                id: BusId(id),
                site: AssetId(7),
                volts,
            });
        }
        inv.sources = vec![
            Source {
                id: SourceId(1),
                bus: BusId(1),
                kind: SourceKind::Generator,
                max_watts: 30_000,
            },
            Source {
                id: SourceId(2),
                bus: BusId(1),
                kind: SourceKind::Import,
                max_watts: 50_000,
            },
        ];
        inv.lines.push(Line {
            id: LineId(1),
            a: BusId(1),
            b: BusId(2),
            max_watts: 60_000,
            resistance_milliohms: 80,
        });
        inv.transformers.push(Transformer {
            id: TransformerId(1),
            a: BusId(2),
            b: BusId(3),
            max_watts: 40_000,
        });
        inv.storage.push(Storage {
            id: StorageId(1),
            bus: BusId(3),
            capacity_wh: 20_000,
            max_charge_watts: 10_000,
            max_discharge_watts: 10_000,
            efficiency_permille: 900,
        });
        for port in buildings
            .ports()
            .iter()
            .filter(|p| p.utility == Utility::Electricity)
        {
            let building = buildings
                .building(port.building)
                .ok_or(ElectricalError::InvalidPort)?;
            let bus = BusId(3 + building.id.0);
            inv.buses.push(Bus {
                id: bus,
                site: building.site,
                volts: 240,
            });
            let line = LineId(1 + building.id.0);
            inv.lines.push(Line {
                id: line,
                a: BusId(3),
                b: bus,
                max_watts: 8_000,
                resistance_milliohms: 120,
            });
            inv.connections.push(Connection { port: port.id, bus });
        }
        for line in &inv.lines {
            inv.protection.push(Protection {
                id: ProtectionId(line.id.0),
                target: Protected::Line(line.id),
                trip_watts: line.max_watts,
            });
        }
        inv.protection.push(Protection {
            id: ProtectionId(100),
            target: Protected::Transformer(TransformerId(1)),
            trip_watts: 40_000,
        });
        Self::new(sites, buildings, inv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::zoning::LandRegister;

    fn fixture() -> (Topology, BuildingRegister, ElectricalTopology) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let electrical = ElectricalTopology::fixture(&sites, &buildings).unwrap();
        (sites, buildings, electrical)
    }

    #[test]
    fn topology_is_canonical_and_bound_to_electricity_ports() {
        let (sites, buildings, grid) = fixture();
        assert_eq!(grid.inventory().buses.len(), 8);
        assert_eq!(grid.inventory().connections.len(), 5);
        for connection in &grid.inventory().connections {
            assert_eq!(grid.reachable(BusId(1), connection.bus), Some(true));
        }
        assert_eq!(grid.reachable(BusId(1), BusId(99)), None);
        let mut reversed = grid.inventory().clone();
        reversed.buses.reverse();
        reversed.sources.reverse();
        reversed.lines.reverse();
        reversed.transformers.reverse();
        reversed.storage.reverse();
        reversed.protection.reverse();
        reversed.connections.reverse();
        let canonical = ElectricalTopology::new(&sites, &buildings, reversed).unwrap();
        assert_eq!(canonical, grid);
        assert_eq!(canonical.canonical_bytes(), grid.canonical_bytes());
    }

    #[test]
    fn rejects_invalid_equipment_and_reports_islands() {
        let (sites, buildings, grid) = fixture();
        let mut inv = grid.inventory().clone();
        inv.buses.push(inv.buses[0]);
        assert_eq!(
            ElectricalTopology::new(&sites, &buildings, inv),
            Err(ElectricalError::InvalidId)
        );
        let mut inv = grid.inventory().clone();
        inv.lines[0].b = BusId(3);
        assert_eq!(
            ElectricalTopology::new(&sites, &buildings, inv),
            Err(ElectricalError::VoltageMismatch)
        );
        let mut inv = grid.inventory().clone();
        inv.storage[0].efficiency_permille = 1001;
        assert_eq!(
            ElectricalTopology::new(&sites, &buildings, inv),
            Err(ElectricalError::InvalidEquipment)
        );
        let mut inv = grid.inventory().clone();
        inv.connections.pop();
        assert_eq!(
            ElectricalTopology::new(&sites, &buildings, inv),
            Err(ElectricalError::MissingPort)
        );
        let mut inv = grid.inventory().clone();
        inv.lines.retain(|l| l.id != LineId(2));
        inv.protection
            .retain(|p| p.target != Protected::Line(LineId(2)));
        let island = ElectricalTopology::new(&sites, &buildings, inv).unwrap();
        assert_eq!(island.reachable(BusId(1), BusId(4)), Some(false));
    }
}

#[cfg(test)]
mod evidence {
    use super::*;
    use crate::physical::PhysicalWorld;
    use crate::regional::{Config, Input};

    #[test]
    fn matched_topology_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = PhysicalWorld::with_condition(config, seed).unwrap();
                        let initial = ElectricalTopology::fixture(
                            world.topology(),
                            world.buildings().unwrap(),
                        )
                        .unwrap();
                        if shock {
                            world.apply(Input::SupplyCapacity(3)).unwrap();
                        }
                        world.apply(Input::Advance(days)).unwrap();
                        let restored = PhysicalWorld::restore(&world.snapshot()).unwrap();
                        let final_grid = ElectricalTopology::fixture(
                            restored.topology(),
                            restored.buildings().unwrap(),
                        )
                        .unwrap();
                        assert_eq!(initial, final_grid);
                        assert_eq!(world, restored);
                        for port in &final_grid.inventory().connections {
                            assert_eq!(final_grid.reachable(BusId(1), port.bus), Some(true));
                        }
                        println!("EL01_ROW seed={seed} reserve={reserve} days={days} shock={shock} buses={} lines={} transformers={} ports={} bytes={} replay_equal=true",
                            final_grid.inventory().buses.len(), final_grid.inventory().lines.len(),
                            final_grid.inventory().transformers.len(), final_grid.inventory().connections.len(),
                            final_grid.canonical_bytes().len());
                    }
                }
            }
        }
    }
}
