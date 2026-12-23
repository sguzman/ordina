//! WA01: static water and wastewater inventory. Connectivity conveys no flow.

pub mod billing;
pub mod coupling;
pub mod distribution;
pub mod maintenance;
pub mod plumbing;
#[cfg(test)]
mod review;
pub mod sewer;
pub mod supply;
use crate::physical::buildings::{BuildingId, BuildingRegister, PortId, Utility};
use crate::physical::{AssetId, Site, Topology};
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 256;
const MAGIC: &[u8; 8] = b"ORDWAT01";

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(pub u64);
    };
}
id_type!(NodeId);
id_type!(PipeId);
id_type!(ValveId);
id_type!(FixtureId);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Medium {
    Raw,
    Potable,
    Wastewater,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Source {
        liters_per_hour: u64,
    },
    Treatment {
        liters_per_hour: u64,
    },
    Tank {
        capacity_liters: u64,
    },
    Junction,
    Pump {
        liters_per_hour: u64,
        electricity: PortId,
    },
    Building {
        port: PortId,
    },
    Outfall {
        liters_per_hour: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: NodeId,
    pub site: AssetId,
    pub medium: Medium,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pipe {
    pub id: PipeId,
    pub from: NodeId,
    pub to: NodeId,
    pub length_m: u64,
    pub liters_per_hour: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Valve {
    pub id: ValveId,
    pub pipe: PipeId,
    pub normally_open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fixture {
    pub id: FixtureId,
    pub building: BuildingId,
    pub inlet: NodeId,
    pub sewer: NodeId,
    pub liters_per_hour: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventory {
    pub nodes: Vec<Node>,
    pub pipes: Vec<Pipe>,
    pub valves: Vec<Valve>,
    pub fixtures: Vec<Fixture>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterError {
    Capacity,
    InvalidId,
    UnknownSite,
    InvalidNode,
    UnknownNode,
    InvalidPipe,
    InvalidValve,
    InvalidPort,
    MissingPort,
    InvalidFixture,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaterTopology {
    inventory: Inventory,
}

fn valid_ids(ids: impl Iterator<Item = u64>) -> bool {
    let mut last = 0;
    for id in ids {
        if id <= last {
            return false;
        }
        last = id;
    }
    true
}

impl WaterTopology {
    pub fn new(
        sites: &Topology,
        buildings: &BuildingRegister,
        mut inv: Inventory,
    ) -> Result<Self, WaterError> {
        if [
            inv.nodes.len(),
            inv.pipes.len(),
            inv.valves.len(),
            inv.fixtures.len(),
        ]
        .into_iter()
        .any(|n| n > LIMIT)
        {
            return Err(WaterError::Capacity);
        }
        inv.nodes.sort_by_key(|v| v.id);
        inv.pipes.sort_by_key(|v| v.id);
        inv.valves.sort_by_key(|v| v.id);
        inv.fixtures.sort_by_key(|v| v.id);
        if !valid_ids(inv.nodes.iter().map(|v| v.id.0))
            || !valid_ids(inv.pipes.iter().map(|v| v.id.0))
            || !valid_ids(inv.valves.iter().map(|v| v.id.0))
            || !valid_ids(inv.fixtures.iter().map(|v| v.id.0))
        {
            return Err(WaterError::InvalidId);
        }
        let nodes: BTreeMap<_, _> = inv.nodes.iter().map(|n| (n.id, n)).collect();
        let mut ports = BTreeSet::new();
        let port_at = |id: PortId, site: AssetId, utility: Utility| {
            buildings.ports().iter().any(|p| {
                p.id == id
                    && p.utility == utility
                    && buildings
                        .building(p.building)
                        .is_some_and(|b| b.site == site)
            })
        };
        for n in &inv.nodes {
            let site = sites.asset(n.site).ok_or(WaterError::UnknownSite)?;
            if matches!(
                n.kind,
                Kind::Source { .. }
                    | Kind::Treatment { .. }
                    | Kind::Tank { .. }
                    | Kind::Outfall { .. }
            ) && site.site != Site::WaterReserve
            {
                return Err(WaterError::InvalidNode);
            }
            let valid = match n.kind {
                Kind::Source { liters_per_hour } => n.medium == Medium::Raw && liters_per_hour > 0,
                Kind::Treatment { liters_per_hour } => {
                    n.medium == Medium::Potable && liters_per_hour > 0
                }
                Kind::Tank { capacity_liters } => {
                    n.medium == Medium::Potable && capacity_liters > 0
                }
                Kind::Junction => true,
                Kind::Pump {
                    liters_per_hour,
                    electricity,
                } => {
                    n.medium == Medium::Potable
                        && liters_per_hour > 0
                        && port_at(electricity, n.site, Utility::Electricity)
                        && ports.insert(electricity)
                }
                Kind::Building { port } => {
                    let utility = match n.medium {
                        Medium::Potable => Utility::PotableWater,
                        Medium::Wastewater => Utility::Wastewater,
                        Medium::Raw => return Err(WaterError::InvalidPort),
                    };
                    if !port_at(port, n.site, utility) || !ports.insert(port) {
                        return Err(WaterError::InvalidPort);
                    }
                    true
                }
                Kind::Outfall { liters_per_hour } => {
                    n.medium == Medium::Wastewater && liters_per_hour > 0
                }
            };
            if !valid {
                return Err(WaterError::InvalidNode);
            }
        }
        for p in buildings
            .ports()
            .iter()
            .filter(|p| p.utility != Utility::Electricity)
        {
            if !ports.contains(&p.id) {
                return Err(WaterError::MissingPort);
            }
        }
        let mut pairs = BTreeSet::new();
        for p in &inv.pipes {
            let a = nodes.get(&p.from).ok_or(WaterError::UnknownNode)?;
            let b = nodes.get(&p.to).ok_or(WaterError::UnknownNode)?;
            let treatment = matches!(b.kind, Kind::Treatment { .. }) && a.medium == Medium::Raw;
            if p.from == p.to
                || p.length_m == 0
                || p.liters_per_hour == 0
                || (a.medium != b.medium && !treatment)
                || (matches!(a.kind, Kind::Building { .. }) && a.medium == Medium::Potable)
                || (matches!(b.kind, Kind::Building { .. }) && b.medium == Medium::Wastewater)
                || (matches!(b.kind, Kind::Treatment { .. }) && a.medium != Medium::Raw)
                || matches!(a.kind, Kind::Outfall { .. })
                || matches!(b.kind, Kind::Source { .. })
                || !pairs.insert((p.from, p.to))
            {
                return Err(WaterError::InvalidPipe);
            }
        }
        let mut valved = BTreeSet::new();
        for v in &inv.valves {
            if !inv.pipes.iter().any(|p| p.id == v.pipe) || !valved.insert(v.pipe) {
                return Err(WaterError::InvalidValve);
            }
        }
        let mut covered = BTreeSet::new();
        for f in &inv.fixtures {
            let inlet = nodes.get(&f.inlet).ok_or(WaterError::UnknownNode)?;
            let sewer = nodes.get(&f.sewer).ok_or(WaterError::UnknownNode)?;
            let building = buildings
                .building(f.building)
                .ok_or(WaterError::InvalidFixture)?;
            if f.liters_per_hour == 0
                || inlet.site != building.site
                || sewer.site != building.site
                || inlet.medium != Medium::Potable
                || sewer.medium != Medium::Wastewater
                || !matches!(inlet.kind, Kind::Building { .. })
                || !matches!(sewer.kind, Kind::Building { .. })
                || !covered.insert(f.building)
            {
                return Err(WaterError::InvalidFixture);
            }
        }
        if covered.len() != buildings.buildings().len() {
            return Err(WaterError::InvalidFixture);
        }
        Ok(Self { inventory: inv })
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    /// Directed structural reachability, optionally excluding closed valves.
    pub fn reachable(&self, from: NodeId, to: NodeId, closed: &BTreeSet<ValveId>) -> Option<bool> {
        let inv = &self.inventory;
        if !inv.nodes.iter().any(|n| n.id == from)
            || !inv.nodes.iter().any(|n| n.id == to)
            || closed
                .iter()
                .any(|id| !inv.valves.iter().any(|v| v.id == *id))
        {
            return None;
        }
        let blocked: BTreeSet<_> = inv
            .valves
            .iter()
            .filter(|v| !v.normally_open || closed.contains(&v.id))
            .map(|v| v.pipe)
            .collect();
        let mut seen = BTreeSet::from([from]);
        loop {
            let previous = seen.len();
            for p in &inv.pipes {
                if !blocked.contains(&p.id) && seen.contains(&p.from) {
                    seen.insert(p.to);
                }
            }
            if previous == seen.len() {
                return Some(seen.contains(&to));
            }
        }
    }

    pub fn fixture(sites: &Topology, buildings: &BuildingRegister) -> Result<Self, WaterError> {
        let reserve = sites
            .assets()
            .iter()
            .find(|a| a.site == Site::WaterReserve)
            .ok_or(WaterError::UnknownSite)?
            .id;
        let first = buildings
            .buildings()
            .first()
            .ok_or(WaterError::InvalidFixture)?;
        let power = buildings
            .port(first.id, Utility::Electricity)
            .ok_or(WaterError::InvalidPort)?
            .id;
        let mut inv = Inventory::default();
        for (id, medium, kind, site) in [
            (
                1,
                Medium::Raw,
                Kind::Source {
                    liters_per_hour: 30_000,
                },
                reserve,
            ),
            (
                2,
                Medium::Potable,
                Kind::Treatment {
                    liters_per_hour: 25_000,
                },
                reserve,
            ),
            (
                3,
                Medium::Potable,
                Kind::Tank {
                    capacity_liters: 100_000,
                },
                reserve,
            ),
            (
                4,
                Medium::Potable,
                Kind::Pump {
                    liters_per_hour: 20_000,
                    electricity: power,
                },
                first.site,
            ),
            (5, Medium::Potable, Kind::Junction, reserve),
            (6, Medium::Wastewater, Kind::Junction, reserve),
            (
                7,
                Medium::Wastewater,
                Kind::Outfall {
                    liters_per_hour: 20_000,
                },
                reserve,
            ),
        ] {
            inv.nodes.push(Node {
                id: NodeId(id),
                site,
                medium,
                kind,
            });
        }
        for (i, (a, b)) in [(1, 2), (2, 3), (3, 4), (4, 5), (6, 7)]
            .into_iter()
            .enumerate()
        {
            inv.pipes.push(Pipe {
                id: PipeId(i as u64 + 1),
                from: NodeId(a),
                to: NodeId(b),
                length_m: 10,
                liters_per_hour: 20_000,
            });
        }
        for (i, b) in buildings.buildings().iter().enumerate() {
            let inlet = NodeId(10 + i as u64 * 2);
            let sewer = NodeId(inlet.0 + 1);
            for (id, medium, utility) in [
                (inlet, Medium::Potable, Utility::PotableWater),
                (sewer, Medium::Wastewater, Utility::Wastewater),
            ] {
                let port = buildings
                    .port(b.id, utility)
                    .ok_or(WaterError::InvalidPort)?
                    .id;
                inv.nodes.push(Node {
                    id,
                    site: b.site,
                    medium,
                    kind: Kind::Building { port },
                });
            }
            let pipe = PipeId(10 + i as u64 * 2);
            inv.pipes.push(Pipe {
                id: pipe,
                from: NodeId(5),
                to: inlet,
                length_m: 50,
                liters_per_hour: 4000,
            });
            inv.pipes.push(Pipe {
                id: PipeId(pipe.0 + 1),
                from: sewer,
                to: NodeId(6),
                length_m: 50,
                liters_per_hour: 4000,
            });
            inv.valves.push(Valve {
                id: ValveId(i as u64 + 1),
                pipe,
                normally_open: true,
            });
            inv.fixtures.push(Fixture {
                id: FixtureId(i as u64 + 1),
                building: b.id,
                inlet,
                sewer,
                liters_per_hour: 2000,
            });
        }
        Self::new(sites, buildings, inv)
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let inv = &self.inventory;
        let mut words = vec![
            inv.nodes.len() as u64,
            inv.pipes.len() as u64,
            inv.valves.len() as u64,
            inv.fixtures.len() as u64,
        ];
        for n in &inv.nodes {
            let medium = match n.medium {
                Medium::Raw => 0,
                Medium::Potable => 1,
                Medium::Wastewater => 2,
            };
            let (tag, value, port) = match n.kind {
                Kind::Source { liters_per_hour } => (0, liters_per_hour, 0),
                Kind::Treatment { liters_per_hour } => (1, liters_per_hour, 0),
                Kind::Tank { capacity_liters } => (2, capacity_liters, 0),
                Kind::Junction => (3, 0, 0),
                Kind::Pump {
                    liters_per_hour,
                    electricity,
                } => (4, liters_per_hour, electricity.0),
                Kind::Building { port } => (5, 0, port.0),
                Kind::Outfall { liters_per_hour } => (6, liters_per_hour, 0),
            };
            words.extend([n.id.0, n.site.0, medium, tag, value, port]);
        }
        for p in &inv.pipes {
            words.extend([p.id.0, p.from.0, p.to.0, p.length_m, p.liters_per_hour]);
        }
        for v in &inv.valves {
            words.extend([v.id.0, v.pipe.0, u64::from(v.normally_open)]);
        }
        for f in &inv.fixtures {
            words.extend([
                f.id.0,
                f.building.0,
                f.inlet.0,
                f.sewer.0,
                f.liters_per_hour,
            ]);
        }
        let mut bytes = MAGIC.to_vec();
        for w in words {
            bytes.extend(w.to_le_bytes());
        }
        bytes
    }

    pub fn restore(
        sites: &Topology,
        buildings: &BuildingRegister,
        bytes: &[u8],
    ) -> Result<Self, WaterError> {
        if !bytes.starts_with(MAGIC) || bytes.len() > 100_000 {
            return Err(WaterError::Snapshot);
        }
        let (chunks, remainder) = bytes[MAGIC.len()..].as_chunks::<8>();
        if !remainder.is_empty() {
            return Err(WaterError::Snapshot);
        }
        let mut data = chunks.iter();
        let mut read = || -> Result<u64, WaterError> {
            let chunk = data.next().ok_or(WaterError::Snapshot)?;
            Ok(u64::from_le_bytes(*chunk))
        };
        let counts = [read()?, read()?, read()?, read()?];
        if counts.iter().any(|&n| n > LIMIT as u64) {
            return Err(WaterError::Snapshot);
        }
        let mut inv = Inventory::default();
        for _ in 0..counts[0] {
            let id = NodeId(read()?);
            let site = AssetId(read()?);
            let medium = match read()? {
                0 => Medium::Raw,
                1 => Medium::Potable,
                2 => Medium::Wastewater,
                _ => return Err(WaterError::Snapshot),
            };
            let tag = read()?;
            let value = read()?;
            let port = read()?;
            let kind = match tag {
                0 => Kind::Source {
                    liters_per_hour: value,
                },
                1 => Kind::Treatment {
                    liters_per_hour: value,
                },
                2 => Kind::Tank {
                    capacity_liters: value,
                },
                3 => Kind::Junction,
                4 => Kind::Pump {
                    liters_per_hour: value,
                    electricity: PortId(port),
                },
                5 => Kind::Building { port: PortId(port) },
                6 => Kind::Outfall {
                    liters_per_hour: value,
                },
                _ => return Err(WaterError::Snapshot),
            };
            inv.nodes.push(Node {
                id,
                site,
                medium,
                kind,
            });
        }
        for _ in 0..counts[1] {
            inv.pipes.push(Pipe {
                id: PipeId(read()?),
                from: NodeId(read()?),
                to: NodeId(read()?),
                length_m: read()?,
                liters_per_hour: read()?,
            });
        }
        for _ in 0..counts[2] {
            let id = ValveId(read()?);
            let pipe = PipeId(read()?);
            let normally_open = match read()? {
                0 => false,
                1 => true,
                _ => return Err(WaterError::Snapshot),
            };
            inv.valves.push(Valve {
                id,
                pipe,
                normally_open,
            });
        }
        for _ in 0..counts[3] {
            inv.fixtures.push(Fixture {
                id: FixtureId(read()?),
                building: BuildingId(read()?),
                inlet: NodeId(read()?),
                sewer: NodeId(read()?),
                liters_per_hour: read()?,
            });
        }
        let world = Self::new(sites, buildings, inv)?;
        if world.canonical_bytes() != bytes {
            return Err(WaterError::Snapshot);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::zoning::LandRegister;

    fn fixture() -> (Topology, BuildingRegister, WaterTopology) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let water = WaterTopology::fixture(&sites, &buildings).unwrap();
        (sites, buildings, water)
    }

    #[test]
    fn water_bindings_and_valves() {
        let (_, _, water) = fixture();
        for f in &water.inventory.fixtures {
            assert_eq!(
                water.reachable(NodeId(1), f.inlet, &BTreeSet::new()),
                Some(true)
            );
            assert_eq!(
                water.reachable(f.sewer, NodeId(7), &BTreeSet::new()),
                Some(true)
            );
            assert_eq!(
                water.reachable(f.inlet, f.sewer, &BTreeSet::new()),
                Some(false)
            );
        }
        assert_eq!(
            water.reachable(NodeId(1), NodeId(10), &BTreeSet::from([ValveId(1)])),
            Some(false)
        );
        assert_eq!(
            water.reachable(NodeId(1), NodeId(12), &BTreeSet::from([ValveId(1)])),
            Some(true)
        );
        assert_eq!(
            water.reachable(NodeId(1), NodeId(12), &BTreeSet::from([ValveId(999)])),
            None
        );
    }

    #[test]
    fn rejects_invalid_inventory_and_replays_canonically() {
        let (sites, buildings, water) = fixture();
        let mut inv = water.inventory.clone();
        inv.nodes.reverse();
        inv.pipes.reverse();
        inv.valves.reverse();
        inv.fixtures.reverse();
        assert_eq!(WaterTopology::new(&sites, &buildings, inv).unwrap(), water);
        let mut inv = water.inventory.clone();
        inv.pipes[0].to = NodeId(7);
        assert_eq!(
            WaterTopology::new(&sites, &buildings, inv),
            Err(WaterError::InvalidPipe)
        );
        let mut inv = water.inventory.clone();
        inv.fixtures[0].sewer = inv.fixtures[1].sewer;
        assert_eq!(
            WaterTopology::new(&sites, &buildings, inv),
            Err(WaterError::InvalidFixture)
        );
        let mut inv = water.inventory.clone();
        inv.nodes.retain(|n| n.id != NodeId(10));
        assert_eq!(
            WaterTopology::new(&sites, &buildings, inv),
            Err(WaterError::MissingPort)
        );
        let bytes = water.canonical_bytes();
        assert_eq!(
            WaterTopology::restore(&sites, &buildings, &bytes).unwrap(),
            water
        );
        for len in [0, 7, 15, bytes.len() - 1] {
            assert!(WaterTopology::restore(&sites, &buildings, &bytes[..len]).is_err());
        }
        let mut trailing = bytes;
        trailing.push(0);
        assert!(WaterTopology::restore(&sites, &buildings, &trailing).is_err());
    }

    #[test]
    fn matched_water_topology_evidence() {
        let (sites, buildings, water) = fixture();
        for fixture in &water.inventory.fixtures {
            for closed in [false, true] {
                for reverse in [false, true] {
                    let valve = ValveId(fixture.id.0);
                    let valves = if closed {
                        BTreeSet::from([valve])
                    } else {
                        BTreeSet::new()
                    };
                    let (from, to) = if reverse {
                        (fixture.inlet, NodeId(1))
                    } else {
                        (NodeId(1), fixture.inlet)
                    };
                    let reachable = water.reachable(from, to, &valves).unwrap();
                    assert_eq!(reachable, !closed && !reverse);
                    assert_eq!(
                        WaterTopology::restore(&sites, &buildings, &water.canonical_bytes())
                            .unwrap(),
                        water
                    );
                    println!("WA01_ROW fixture={} closed={closed} reverse={reverse} reachable={reachable} replay_equal=true", fixture.id.0);
                }
            }
        }
    }
}
