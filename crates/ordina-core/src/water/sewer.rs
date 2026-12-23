//! WA06: combined sewer conveyance, finite storage and storm runoff.
use super::plumbing;
use super::{FixtureId, Kind, Medium, NodeId, PipeId, ValveId, WaterTopology};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const VERSION: u8 = 1;
const LIMIT: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Catchment {
    /// Surface area at the wastewater junction, in square meters.
    pub area_m2: u64,
    pub runoff_permille: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Inflow {
    pub sewer: u64,
    /// Indoor overflow reaching the surface outside the sewer.
    pub surface: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub hours: u8,
    pub buildings: BTreeMap<FixtureId, Inflow>,
    /// Rain depth over this interval, in millimeters. Missing means zero.
    pub rain_mm: BTreeMap<NodeId, u64>,
    pub closed: BTreeSet<ValveId>,
    pub isolated: BTreeSet<PipeId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub building_sewer: u128,
    pub building_surface: u128,
    pub rainfall: u128,
    pub infiltration: u128,
    pub runoff: u128,
    pub discharged: BTreeMap<NodeId, u64>,
    pub pipes: BTreeMap<PipeId, u64>,
    pub overflow: BTreeMap<NodeId, u64>,
    pub stored_before: u128,
    pub stored_after: u128,
}

impl Receipt {
    pub fn balanced(&self) -> bool {
        let discharge: u128 = self.discharged.values().map(|&n| u128::from(n)).sum();
        let overflow: u128 = self.overflow.values().map(|&n| u128::from(n)).sum();
        self.rainfall == self.infiltration + self.runoff
            && self.stored_before + self.building_sewer + self.building_surface + self.rainfall
                == self.stored_after + discharge + overflow + self.infiltration
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Hours,
    Fixture,
    Weather,
    Isolation,
    Overflow,
    JournalFull,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sewer {
    topology: WaterTopology,
    capacity: BTreeMap<NodeId, u64>,
    catchments: BTreeMap<NodeId, Catchment>,
    opening: BTreeMap<NodeId, u64>,
    storage: BTreeMap<NodeId, u64>,
    history: Vec<Request>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    topology: Vec<u8>,
    capacity: BTreeMap<NodeId, u64>,
    catchments: BTreeMap<NodeId, Catchment>,
    opening: BTreeMap<NodeId, u64>,
    history: Vec<Request>,
}

impl Sewer {
    pub fn new(
        topology: &WaterTopology,
        capacity: BTreeMap<NodeId, u64>,
        catchments: BTreeMap<NodeId, Catchment>,
        opening: BTreeMap<NodeId, u64>,
    ) -> Result<Self, Error> {
        let nodes = &topology.inventory().nodes;
        let storable = |id: &NodeId| {
            nodes.iter().any(|n| {
                n.id == *id
                    && n.medium == Medium::Wastewater
                    && matches!(n.kind, Kind::Junction | Kind::Building { .. })
            })
        };
        if capacity.keys().ne(opening.keys())
            || capacity.keys().any(|id| !storable(id))
            || opening.iter().any(|(id, &v)| v > capacity[id])
            || catchments.iter().any(|(id, c)| {
                !nodes.iter().any(|n| {
                    n.id == *id
                        && n.medium == Medium::Wastewater
                        && matches!(n.kind, Kind::Junction)
                }) || c.area_m2 == 0
                    || c.runoff_permille > 1000
            })
        {
            return Err(Error::Config);
        }
        Ok(Self {
            topology: topology.clone(),
            capacity,
            catchments,
            opening: opening.clone(),
            storage: opening,
            history: Vec::new(),
        })
    }

    pub fn storage(&self) -> &BTreeMap<NodeId, u64> {
        &self.storage
    }

    pub fn from_plumbing(receipt: &plumbing::Receipt) -> BTreeMap<FixtureId, Inflow> {
        receipt
            .fixtures
            .iter()
            .map(|(&id, a)| {
                (
                    id,
                    Inflow {
                        sewer: a.sewer,
                        surface: a.overflow,
                    },
                )
            })
            .collect()
    }

    // Shortest directed wastewater route. Pipe IDs break ties.
    fn route(&self, from: NodeId, blocked: &BTreeSet<PipeId>) -> Option<(NodeId, Vec<PipeId>)> {
        let inv = self.topology.inventory();
        let mut seen = BTreeSet::from([from]);
        let mut prev = BTreeMap::new();
        let mut queue = VecDeque::from([from]);
        while let Some(id) = queue.pop_front() {
            if inv
                .nodes
                .iter()
                .any(|n| n.id == id && matches!(n.kind, Kind::Outfall { .. }))
            {
                let mut path = Vec::new();
                let mut at = id;
                while at != from {
                    let (prior, pipe) = prev[&at];
                    path.push(pipe);
                    at = prior;
                }
                path.reverse();
                return Some((id, path));
            }
            for p in &inv.pipes {
                if p.from == id
                    && !blocked.contains(&p.id)
                    && inv
                        .nodes
                        .iter()
                        .any(|n| n.id == p.to && n.medium == Medium::Wastewater)
                    && seen.insert(p.to)
                {
                    prev.insert(p.to, (id, p.id));
                    queue.push_back(p.to);
                }
            }
        }
        None
    }

    pub fn step(&mut self, request: Request) -> Result<Receipt, Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::JournalFull);
        }
        if !(1..=24).contains(&request.hours) {
            return Err(Error::Hours);
        }
        let inv = self.topology.inventory();
        if request
            .buildings
            .keys()
            .any(|id| !inv.fixtures.iter().any(|f| f.id == *id))
        {
            return Err(Error::Fixture);
        }
        if request
            .rain_mm
            .keys()
            .any(|id| !self.catchments.contains_key(id))
        {
            return Err(Error::Weather);
        }
        if request
            .closed
            .iter()
            .any(|id| !inv.valves.iter().any(|v| v.id == *id))
            || request
                .isolated
                .iter()
                .any(|id| !inv.pipes.iter().any(|p| p.id == *id))
        {
            return Err(Error::Isolation);
        }
        let mut blocked = request.isolated.clone();
        for valve in &inv.valves {
            if !valve.normally_open || request.closed.contains(&valve.id) {
                blocked.insert(valve.pipe);
            }
        }
        let mut receipt = Receipt {
            building_sewer: 0,
            building_surface: 0,
            rainfall: 0,
            infiltration: 0,
            runoff: 0,
            discharged: BTreeMap::new(),
            pipes: BTreeMap::new(),
            overflow: BTreeMap::new(),
            stored_before: self.storage.values().map(|&v| u128::from(v)).sum(),
            stored_after: 0,
        };
        let mut incoming = self.storage.clone();
        let add = |map: &mut BTreeMap<NodeId, u64>, id: NodeId, v: u64| -> Result<(), Error> {
            let entry = map.entry(id).or_default();
            *entry = entry.checked_add(v).ok_or(Error::Overflow)?;
            Ok(())
        };
        for (&id, inflow) in &request.buildings {
            let fixture = inv
                .fixtures
                .iter()
                .find(|f| f.id == id)
                .ok_or(Error::Fixture)?;
            receipt.building_sewer += u128::from(inflow.sewer);
            receipt.building_surface += u128::from(inflow.surface);
            add(&mut incoming, fixture.sewer, inflow.sewer)?;
            if inflow.surface > 0 {
                add(&mut receipt.overflow, fixture.sewer, inflow.surface)?;
            }
        }
        for (&id, &rain) in &request.rain_mm {
            let c = self.catchments[&id];
            // One millimeter over one square meter is one liter.
            let total = u128::from(
                u64::try_from(u128::from(rain) * u128::from(c.area_m2))
                    .map_err(|_| Error::Overflow)?,
            );
            let runoff = total
                .checked_mul(u128::from(c.runoff_permille))
                .ok_or(Error::Overflow)?
                / 1000;
            receipt.rainfall = receipt.rainfall.checked_add(total).ok_or(Error::Overflow)?;
            receipt.runoff = receipt.runoff.checked_add(runoff).ok_or(Error::Overflow)?;
            receipt.infiltration = receipt
                .infiltration
                .checked_add(total - runoff)
                .ok_or(Error::Overflow)?;
            add(
                &mut incoming,
                id,
                u64::try_from(runoff).map_err(|_| Error::Overflow)?,
            )?;
        }
        let hours = u128::from(request.hours);
        let mut storage: BTreeMap<_, _> = self.capacity.keys().map(|&id| (id, 0)).collect();
        for (source, volume) in incoming {
            let mut sent = 0;
            if volume > 0 {
                if let Some((outfall, path)) = self.route(source, &blocked) {
                    let node = inv
                        .nodes
                        .iter()
                        .find(|n| n.id == outfall)
                        .ok_or(Error::Config)?;
                    let Kind::Outfall { liters_per_hour } = node.kind else {
                        return Err(Error::Config);
                    };
                    let already = receipt.discharged.get(&outfall).copied().unwrap_or(0);
                    let mut available =
                        (u128::from(liters_per_hour) * hours).saturating_sub(u128::from(already));
                    for id in &path {
                        let pipe = inv
                            .pipes
                            .iter()
                            .find(|p| p.id == *id)
                            .ok_or(Error::Config)?;
                        let used = receipt.pipes.get(id).copied().unwrap_or(0);
                        available = available.min(
                            (u128::from(pipe.liters_per_hour) * hours)
                                .saturating_sub(u128::from(used)),
                        );
                    }
                    sent = volume.min(available.min(u128::from(u64::MAX)) as u64);
                    if sent > 0 {
                        receipt
                            .discharged
                            .insert(outfall, already.checked_add(sent).ok_or(Error::Overflow)?);
                        for id in path {
                            let entry = receipt.pipes.entry(id).or_default();
                            *entry = entry.checked_add(sent).ok_or(Error::Overflow)?;
                        }
                    }
                }
            }
            let left = volume - sent;
            let retained = left.min(self.capacity.get(&source).copied().unwrap_or(0));
            if let Some(v) = storage.get_mut(&source) {
                *v = retained;
            }
            if left > retained {
                add(&mut receipt.overflow, source, left - retained)?;
            }
        }
        receipt.stored_after = storage.values().map(|&v| u128::from(v)).sum();
        if !receipt.balanced() {
            return Err(Error::Overflow);
        }
        self.storage = storage;
        self.history.push(request);
        Ok(receipt)
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: VERSION,
            topology: self.topology.canonical_bytes(),
            capacity: self.capacity.clone(),
            catchments: self.catchments.clone(),
            opening: self.opening.clone(),
            history: self.history.clone(),
        }
    }

    pub fn restore(topology: &WaterTopology, snapshot: &Snapshot) -> Result<Self, Error> {
        if snapshot.version != VERSION
            || snapshot.topology != topology.canonical_bytes()
            || snapshot.history.len() > LIMIT
        {
            return Err(Error::Snapshot);
        }
        let mut world = Self::new(
            topology,
            snapshot.capacity.clone(),
            snapshot.catchments.clone(),
            snapshot.opening.clone(),
        )
        .map_err(|_| Error::Snapshot)?;
        for request in &snapshot.history {
            world.step(request.clone()).map_err(|_| Error::Snapshot)?;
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
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, Topology};

    fn fixture() -> (WaterTopology, Sewer) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let topology = WaterTopology::fixture(&sites, &buildings).unwrap();
        let capacity = BTreeMap::from([(NodeId(6), 2000), (NodeId(11), 1000)]);
        let catchments = BTreeMap::from([(
            NodeId(6),
            Catchment {
                area_m2: 1000,
                runoff_permille: 800,
            },
        )]);
        let sewer = Sewer::new(
            &topology,
            capacity,
            catchments,
            BTreeMap::from([(NodeId(6), 0), (NodeId(11), 0)]),
        )
        .unwrap();
        (topology, sewer)
    }

    fn request(rain: u64, volume: u64, isolated: bool) -> Request {
        Request {
            hours: 1,
            buildings: BTreeMap::from([(
                FixtureId(1),
                Inflow {
                    sewer: volume,
                    surface: 100,
                },
            )]),
            rain_mm: BTreeMap::from([(NodeId(6), rain)]),
            closed: BTreeSet::new(),
            isolated: if isolated {
                BTreeSet::from([PipeId(5)])
            } else {
                BTreeSet::new()
            },
        }
    }

    #[test]
    fn blockage_storage_recovery_and_rejection() {
        let (topology, mut sewer) = fixture();
        let blocked = sewer.step(request(10, 2000, true)).unwrap();
        assert!(blocked.balanced());
        assert_eq!(blocked.stored_after, 3000);
        assert!(blocked.overflow.values().sum::<u64>() > 100);
        let recovered = sewer.step(request(0, 0, false)).unwrap();
        assert!(recovered.balanced());
        assert_eq!(recovered.stored_after, 0);
        let before = sewer.clone();
        let mut bad = request(0, 0, false);
        bad.closed.insert(ValveId(999));
        assert_eq!(sewer.step(bad), Err(Error::Isolation));
        assert_eq!(sewer, before);
        assert_eq!(Sewer::restore(&topology, &sewer.snapshot()).unwrap(), sewer);
    }

    #[test]
    fn matched_sewer_evidence() {
        for rain in [0, 5, 50] {
            for volume in [0, 2000, 30_000] {
                for isolated in [false, true] {
                    let (topology, mut sewer) = fixture();
                    let mut repeat = sewer.clone();
                    let req = request(rain, volume, isolated);
                    let receipt = sewer.step(req.clone()).unwrap();
                    assert_eq!(repeat.step(req).unwrap(), receipt);
                    assert!(receipt.balanced());
                    assert_eq!(Sewer::restore(&topology, &sewer.snapshot()).unwrap(), sewer);
                    let discharge: u128 = receipt.discharged.values().map(|&v| u128::from(v)).sum();
                    let overflow: u128 = receipt.overflow.values().map(|&v| u128::from(v)).sum();
                    println!("WA06_ROW rain={rain} volume={volume} isolated={isolated} discharge={discharge} overflow={overflow} stored={} balanced=true replay_equal=true", receipt.stored_after);
                }
            }
        }
    }
}
