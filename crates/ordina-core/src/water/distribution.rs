//! WA03: bounded potable distribution. This is a conservative network approximation.
use super::{FixtureId, Kind, Medium, NodeId, PipeId, ValveId, WaterTopology};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Elevation in millimeters relative to a common datum.
    pub elevation_mm: BTreeMap<NodeId, i64>,
    /// Conservative head loss at rated flow, in millimeters per meter.
    pub loss_mm_per_m: BTreeMap<PipeId, u64>,
    /// Fraction of entering volume lost in each pipe, rounded upward.
    pub leak_permille: BTreeMap<PipeId, u16>,
    pub minimum_head_mm: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub hours: u8,
    /// Finite handoffs from potable tanks, pumps or junctions.
    pub sources: BTreeMap<NodeId, u64>,
    /// Pressure head at each offered source, in millimeters.
    pub head_mm: BTreeMap<NodeId, u64>,
    pub demand: BTreeMap<FixtureId, u64>,
    pub closed: BTreeSet<ValveId>,
    pub isolated: BTreeSet<PipeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Delivery {
    pub requested: u64,
    pub delivered: u64,
    pub unmet: u64,
    pub head_mm: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PipeFlow {
    pub entered: u64,
    pub leaked: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flow {
    pub sources_used: BTreeMap<NodeId, u64>,
    pub pipes: BTreeMap<PipeId, PipeFlow>,
    pub fixtures: BTreeMap<FixtureId, Delivery>,
}

impl Flow {
    pub fn balanced(&self) -> bool {
        let supplied: u128 = self.sources_used.values().map(|&n| u128::from(n)).sum();
        let delivered: u128 = self
            .fixtures
            .values()
            .map(|f| u128::from(f.delivered))
            .sum();
        let leaked: u128 = self.pipes.values().map(|p| u128::from(p.leaked)).sum();
        supplied == delivered + leaked
            && self
                .fixtures
                .values()
                .all(|f| u128::from(f.requested) == u128::from(f.delivered) + u128::from(f.unmet))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Settings,
    Hours,
    Source,
    Fixture,
    Isolation,
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Distribution {
    topology: WaterTopology,
    settings: Settings,
}

impl Distribution {
    pub fn new(topology: &WaterTopology, settings: Settings) -> Result<Self, Error> {
        let inv = topology.inventory();
        let potable: BTreeSet<_> = inv
            .nodes
            .iter()
            .filter(|n| n.medium == Medium::Potable)
            .map(|n| n.id)
            .collect();
        let pipes: BTreeSet<_> = inv.pipes.iter().map(|p| p.id).collect();
        if settings
            .elevation_mm
            .keys()
            .copied()
            .collect::<BTreeSet<_>>()
            != potable
            || settings
                .loss_mm_per_m
                .keys()
                .copied()
                .collect::<BTreeSet<_>>()
                != pipes
            || settings
                .leak_permille
                .keys()
                .copied()
                .collect::<BTreeSet<_>>()
                != pipes
            || settings.leak_permille.values().any(|&v| v > 1000)
        {
            return Err(Error::Settings);
        }
        Ok(Self {
            topology: topology.clone(),
            settings,
        })
    }

    // Breadth first search, with pipe ID breaking ties. Only one route per source
    // and fixture is considered, so this is not a maximum-flow solver.
    pub(super) fn topology(&self) -> &WaterTopology {
        &self.topology
    }

    pub(super) fn route(
        &self,
        from: NodeId,
        to: NodeId,
        blocked: &BTreeSet<PipeId>,
    ) -> Option<Vec<PipeId>> {
        let mut previous = BTreeMap::new();
        let mut seen = BTreeSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(node) = queue.pop_front() {
            if node == to {
                let mut path = Vec::new();
                let mut at = to;
                while at != from {
                    let (prior, pipe) = previous[&at];
                    path.push(pipe);
                    at = prior;
                }
                path.reverse();
                return Some(path);
            }
            for p in &self.topology.inventory().pipes {
                if p.from == node && !blocked.contains(&p.id) && seen.insert(p.to) {
                    previous.insert(p.to, (node, p.id));
                    queue.push_back(p.to);
                }
            }
        }
        None
    }

    fn head(&self, source: NodeId, head: u64, path: &[PipeId]) -> Option<u64> {
        let inv = self.topology.inventory();
        let origin = i128::from(self.settings.elevation_mm[&source]);
        let mut loss = 0u128;
        let mut result = head;
        for id in path {
            let p = inv.pipes.iter().find(|p| p.id == *id)?;
            loss = loss.checked_add(
                u128::from(p.length_m) * u128::from(self.settings.loss_mm_per_m[id]),
            )?;
            let loss = i128::try_from(loss).ok()?;
            let elevation = i128::from(*self.settings.elevation_mm.get(&p.to)?);
            let available = i128::from(head)
                .checked_add(origin)?
                .checked_sub(elevation)?
                .checked_sub(loss)?;
            result = u64::try_from(available).ok()?;
        }
        Some(result)
    }

    // Propagate integer liters through each pipe, checking shared residual capacity.
    fn traverse(
        &self,
        path: &[PipeId],
        input: u64,
        hours: u64,
        used: &BTreeMap<PipeId, PipeFlow>,
    ) -> Option<(u64, Vec<(PipeId, PipeFlow)>)> {
        let mut volume = input;
        let mut flows = Vec::new();
        for id in path {
            let pipe = self
                .topology
                .inventory()
                .pipes
                .iter()
                .find(|p| p.id == *id)?;
            let capacity = u128::from(pipe.liters_per_hour) * u128::from(hours);
            if u128::from(used.get(id).map_or(0, |p| p.entered)) + u128::from(volume) > capacity {
                return None;
            }
            let leaked = (u128::from(volume) * u128::from(self.settings.leak_permille[id]))
                .div_ceil(1000) as u64;
            flows.push((
                *id,
                PipeFlow {
                    entered: volume,
                    leaked,
                },
            ));
            volume -= leaked;
        }
        Some((volume, flows))
    }

    /// Allocate by fixture ID then source ID. Head loss uses rated-flow loss
    /// even at lower flow. Closed valves and isolated pipes block entire routes.
    pub fn allocate(&self, request: &Request) -> Result<Flow, Error> {
        self.allocate_prioritized(request, &BTreeMap::new())
    }

    /// Lower priorities receive scarce water first, with fixture ID breaking ties.
    pub fn allocate_prioritized(
        &self,
        request: &Request,
        priorities: &BTreeMap<FixtureId, u8>,
    ) -> Result<Flow, Error> {
        if !(1..=24).contains(&request.hours) {
            return Err(Error::Hours);
        }
        let inv = self.topology.inventory();
        if priorities
            .keys()
            .any(|id| !inv.fixtures.iter().any(|f| f.id == *id))
        {
            return Err(Error::Fixture);
        }
        if request.sources.keys().ne(request.head_mm.keys())
            || request.sources.keys().any(|id| {
                !inv.nodes.iter().any(|n| {
                    n.id == *id
                        && n.medium == Medium::Potable
                        && matches!(
                            n.kind,
                            Kind::Tank { .. } | Kind::Pump { .. } | Kind::Junction
                        )
                })
            })
        {
            return Err(Error::Source);
        }
        if request
            .demand
            .keys()
            .any(|id| !inv.fixtures.iter().any(|f| f.id == *id))
        {
            return Err(Error::Fixture);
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
        let hours = u64::from(request.hours);
        let mut remaining = request.sources.clone();
        let mut flow = Flow {
            sources_used: request.sources.keys().map(|&id| (id, 0)).collect(),
            pipes: BTreeMap::new(),
            fixtures: BTreeMap::new(),
        };
        let mut ordered: Vec<_> = request.demand.iter().collect();
        ordered.sort_by_key(|(&id, _)| (priorities.get(&id).copied().unwrap_or(u8::MAX), id));
        for (&id, &requested) in ordered {
            let fixture = inv
                .fixtures
                .iter()
                .find(|f| f.id == id)
                .ok_or(Error::Fixture)?;
            let cap = (u128::from(fixture.liters_per_hour) * u128::from(hours))
                .min(u128::from(requested)) as u64;
            let mut delivered = 0;
            let mut minimum_head: Option<u64> = None;
            for (&source, &head) in &request.head_mm {
                if delivered == cap {
                    break;
                }
                let Some(path) = self.route(source, fixture.inlet, &blocked) else {
                    continue;
                };
                let Some(pressure) = self.head(source, head, &path) else {
                    continue;
                };
                if pressure < self.settings.minimum_head_mm {
                    continue;
                }
                let need = cap - delivered;
                let mut low = 0;
                let mut high = remaining[&source];
                while low < high {
                    let mid = low + (high - low).div_ceil(2);
                    let feasible = self
                        .traverse(&path, mid, hours, &flow.pipes)
                        .is_some_and(|(out, _)| out <= need);
                    if feasible {
                        low = mid;
                    } else {
                        high = mid - 1;
                    }
                }
                let (out, _) = self
                    .traverse(&path, low, hours, &flow.pipes)
                    .ok_or(Error::Overflow)?;
                if out == 0 {
                    continue;
                }
                // Avoid wasting input on a rounding plateau.
                let mut first = 0;
                let mut last = low;
                while first < last {
                    let mid = first + (last - first) / 2;
                    if self
                        .traverse(&path, mid, hours, &flow.pipes)
                        .is_some_and(|(v, _)| v >= out)
                    {
                        last = mid;
                    } else {
                        first = mid + 1;
                    }
                }
                let (_, pipes) = self
                    .traverse(&path, first, hours, &flow.pipes)
                    .ok_or(Error::Overflow)?;
                *remaining.get_mut(&source).ok_or(Error::Source)? -= first;
                *flow.sources_used.get_mut(&source).ok_or(Error::Source)? += first;
                for (pipe, value) in pipes {
                    let entry = flow.pipes.entry(pipe).or_default();
                    entry.entered = entry
                        .entered
                        .checked_add(value.entered)
                        .ok_or(Error::Overflow)?;
                    entry.leaked = entry
                        .leaked
                        .checked_add(value.leaked)
                        .ok_or(Error::Overflow)?;
                }
                delivered += out;
                minimum_head = Some(minimum_head.map_or(pressure, |old| old.min(pressure)));
            }
            flow.fixtures.insert(
                id,
                Delivery {
                    requested,
                    delivered,
                    unmet: requested - delivered,
                    head_mm: minimum_head,
                },
            );
        }
        debug_assert!(flow.balanced());
        Ok(flow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::buildings::BuildingRegister;
    use crate::physical::zoning::LandRegister;
    use crate::physical::Topology;

    fn fixture(leak: u16, elevation: i64) -> Distribution {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let topology = WaterTopology::fixture(&sites, &buildings).unwrap();
        let inv = topology.inventory();
        let settings = Settings {
            elevation_mm: inv
                .nodes
                .iter()
                .filter(|n| n.medium == Medium::Potable)
                .map(|n| {
                    (
                        n.id,
                        if matches!(n.kind, Kind::Building { .. }) {
                            elevation
                        } else {
                            0
                        },
                    )
                })
                .collect(),
            loss_mm_per_m: inv.pipes.iter().map(|p| (p.id, 1)).collect(),
            leak_permille: inv.pipes.iter().map(|p| (p.id, leak)).collect(),
            minimum_head_mm: 1000,
        };
        Distribution::new(&topology, settings).unwrap()
    }

    fn request(head: u64, hours: u8) -> Request {
        Request {
            hours,
            sources: BTreeMap::from([(NodeId(3), 100_000)]),
            head_mm: BTreeMap::from([(NodeId(3), head)]),
            demand: (1..=5).map(|i| (FixtureId(i), 10_000)).collect(),
            closed: BTreeSet::new(),
            isolated: BTreeSet::new(),
        }
    }

    #[test]
    fn isolation_and_capacity() {
        let network = fixture(0, 0);
        let mut req = request(10_000, 1);
        req.closed.insert(ValveId(1));
        req.isolated.insert(PipeId(12));
        let flow = network.allocate(&req).unwrap();
        assert_eq!(flow.fixtures[&FixtureId(1)].delivered, 0);
        assert_eq!(flow.fixtures[&FixtureId(2)].delivered, 0);
        assert_eq!(flow.fixtures[&FixtureId(3)].delivered, 2000);
        assert!(flow.balanced());
        req.closed.insert(ValveId(999));
        assert_eq!(network.allocate(&req), Err(Error::Isolation));
    }

    #[test]
    fn matched_distribution_evidence() {
        for leak in [0, 100, 500] {
            for elevation in [0, 5000] {
                for head in [2000, 10_000] {
                    for hours in [1, 6] {
                        let network = fixture(leak, elevation);
                        let req = request(head, hours);
                        let flow = network.allocate(&req).unwrap();
                        assert!(flow.balanced());
                        assert_eq!(network.allocate(&req).unwrap(), flow);
                        let delivered: u64 = flow.fixtures.values().map(|f| f.delivered).sum();
                        let lost: u64 = flow.pipes.values().map(|p| p.leaked).sum();
                        println!("WA03_ROW leak={leak} elevation={elevation} head={head} hours={hours} delivered={delivered} lost={lost} balanced=true repeat_equal=true");
                    }
                }
            }
        }
    }
}
