//! EL03: deterministic radial distribution with bounded, approximate line losses.
use super::{BusId, ElectricalTopology, Protected};
use crate::physical::buildings::PortId;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const MAX_WATTS: u64 = 1_000_000_000;
const MAX_RESISTANCE_MILLIOHMS: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowError {
    InvalidHours,
    UnsupportedEquipment,
    NonRadial,
    UnknownSupply,
    SupplyAboveCapacity,
    UnknownPort,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Edge {
    id: Protected,
    a: BusId,
    b: BusId,
    watts: u64,
    volts: u32,
    resistance: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EdgeFlow {
    pub sent_wh: u64,
    pub loss_wh: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Load {
    pub demand_wh: u64,
    pub delivered_wh: u64,
    pub unmet_wh: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flow {
    pub sources_used: BTreeMap<BusId, u64>,
    pub loads: BTreeMap<PortId, Load>,
    pub edges: BTreeMap<Protected, EdgeFlow>,
}

impl Flow {
    pub fn balanced(&self) -> bool {
        let supplied: u128 = self.sources_used.values().map(|&v| u128::from(v)).sum();
        let delivered: u128 = self
            .loads
            .values()
            .map(|v| u128::from(v.delivered_wh))
            .sum();
        let losses: u128 = self.edges.values().map(|v| u128::from(v.loss_wh)).sum();
        supplied == delivered + losses
            && self.loads.values().all(|v| {
                u128::from(v.demand_wh) == u128::from(v.delivered_wh) + u128::from(v.unmet_wh)
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadialNetwork {
    edges: Vec<Edge>,
    ports: BTreeMap<PortId, BusId>,
    supply_watts: BTreeMap<BusId, u64>,
}

fn path(edges: &[Edge], from: BusId, to: BusId) -> Option<Vec<usize>> {
    if from == to {
        return Some(Vec::new());
    }
    let mut queue = VecDeque::from([from]);
    let mut seen = BTreeSet::from([from]);
    let mut previous = BTreeMap::new();
    while let Some(bus) = queue.pop_front() {
        for (index, edge) in edges.iter().enumerate() {
            let next = if edge.a == bus {
                edge.b
            } else if edge.b == bus {
                edge.a
            } else {
                continue;
            };
            if !seen.insert(next) {
                continue;
            }
            previous.insert(next, (bus, index));
            if next == to {
                let mut result = Vec::new();
                let mut current = to;
                while current != from {
                    let (prior, edge) = previous[&current];
                    result.push(edge);
                    current = prior;
                }
                result.reverse();
                return Some(result);
            }
            queue.push_back(next);
        }
    }
    None
}

impl RadialNetwork {
    /// Open protected edges without altering the installed topology.
    pub fn without(&self, open: &BTreeSet<Protected>) -> Self {
        let mut network = self.clone();
        network.edges.retain(|edge| !open.contains(&edge.id));
        network
    }

    pub fn new(topology: &ElectricalTopology) -> Result<Self, FlowError> {
        let inv = topology.inventory();
        let volts = |id| inv.buses.iter().find(|b| b.id == id).unwrap().volts;
        let mut edges: Vec<Edge> = inv
            .lines
            .iter()
            .map(|l| Edge {
                id: Protected::Line(l.id),
                a: l.a,
                b: l.b,
                watts: l.max_watts,
                volts: volts(l.a),
                resistance: l.resistance_milliohms,
            })
            .chain(inv.transformers.iter().map(|t| Edge {
                id: Protected::Transformer(t.id),
                a: t.a,
                b: t.b,
                watts: t.max_watts,
                volts: volts(t.a),
                resistance: 0,
            }))
            .collect();
        edges.sort_by_key(|e| e.id);
        let mut accepted = Vec::new();
        for edge in &edges {
            if edge.watts > MAX_WATTS || edge.resistance > MAX_RESISTANCE_MILLIOHMS {
                return Err(FlowError::UnsupportedEquipment);
            }
            if path(&accepted, edge.a, edge.b).is_some() {
                return Err(FlowError::NonRadial);
            }
            accepted.push(*edge);
        }
        let mut supply_watts = BTreeMap::<BusId, u64>::new();
        for (bus, watts) in inv
            .sources
            .iter()
            .map(|s| (s.bus, s.max_watts))
            .chain(inv.storage.iter().map(|s| (s.bus, s.max_discharge_watts)))
        {
            if watts > MAX_WATTS {
                return Err(FlowError::UnsupportedEquipment);
            }
            *supply_watts.entry(bus).or_default() += watts;
        }
        Ok(Self {
            edges,
            ports: inv.connections.iter().map(|c| (c.port, c.bus)).collect(),
            supply_watts,
        })
    }

    // Uniform power during the interval. Round I²R losses upward in Wh.
    // Each upstream edge carries downstream delivery plus downstream losses.
    // Charge incremental I²R against aggregate sending energy already allocated.
    fn feasible(
        &self,
        route: &[usize],
        delivered: u64,
        hours: u64,
        used: &[EdgeFlow],
        source_left: u64,
    ) -> Option<(u64, Vec<(usize, EdgeFlow)>)> {
        let mut needed = delivered;
        let mut flows = Vec::with_capacity(route.len());
        for &index in route.iter().rev() {
            let edge = self.edges[index];
            let capacity = edge.watts * hours;
            if needed > capacity - used[index].sent_wh {
                return None;
            }
            let prior = u128::from(used[index].sent_wh);
            let combined = prior + u128::from(needed);
            let resistance = u128::from(edge.resistance);
            let denominator =
                1000 * u128::from(edge.volts) * u128::from(edge.volts) * u128::from(hours);
            let loss = (combined * combined * resistance).div_ceil(denominator)
                - (prior * prior * resistance).div_ceil(denominator);
            let loss = u64::try_from(loss).ok()?;
            let sent = needed.checked_add(loss)?;
            if sent > capacity - used[index].sent_wh {
                return None;
            }
            flows.push((
                index,
                EdgeFlow {
                    sent_wh: sent,
                    loss_wh: loss,
                },
            ));
            needed = sent;
        }
        if needed > source_left {
            return None;
        }
        Some((needed, flows))
    }

    /// Allocate in ascending port then source-bus order. Supply budgets are external
    /// offers for this interval and are not debited from fuel or storage here.
    pub fn allocate(
        &self,
        hours: u8,
        supply: &BTreeMap<BusId, u64>,
        demand: &BTreeMap<PortId, u64>,
    ) -> Result<Flow, FlowError> {
        self.allocate_prioritized(hours, supply, demand, &BTreeMap::new())
    }

    /// Lower priority values receive supply first, with port ID breaking ties.
    pub fn allocate_prioritized(
        &self,
        hours: u8,
        supply: &BTreeMap<BusId, u64>,
        demand: &BTreeMap<PortId, u64>,
        priorities: &BTreeMap<PortId, u8>,
    ) -> Result<Flow, FlowError> {
        if !(1..=24).contains(&hours) {
            return Err(FlowError::InvalidHours);
        }
        let hours = u64::from(hours);
        for (&bus, &wh) in supply {
            let watts = self
                .supply_watts
                .get(&bus)
                .ok_or(FlowError::UnknownSupply)?;
            if wh > watts * hours {
                return Err(FlowError::SupplyAboveCapacity);
            }
        }
        if demand.keys().any(|p| !self.ports.contains_key(p)) {
            return Err(FlowError::UnknownPort);
        }
        let mut sources_used: BTreeMap<_, u64> = supply.keys().map(|&b| (b, 0)).collect();
        let mut used = vec![EdgeFlow::default(); self.edges.len()];
        let mut loads = BTreeMap::new();
        let mut ordered: Vec<_> = demand.iter().collect();
        ordered.sort_by_key(|(&port, _)| (priorities.get(&port).copied().unwrap_or(u8::MAX), port));
        for (&port, &requested) in ordered {
            let mut remaining = requested;
            for (&source, &budget) in supply {
                if remaining == 0 {
                    break;
                }
                let Some(route) = path(&self.edges, source, self.ports[&port]) else {
                    continue;
                };
                let available = budget - sources_used[&source];
                let mut low = 0;
                let mut high = remaining.min(available);
                while low < high {
                    let mid = low + (high - low).div_ceil(2);
                    if self
                        .feasible(&route, mid, hours, &used, available)
                        .is_some()
                    {
                        low = mid;
                    } else {
                        high = mid - 1;
                    }
                }
                if low == 0 {
                    continue;
                }
                let (sent, flows) = self.feasible(&route, low, hours, &used, available).unwrap();
                *sources_used.get_mut(&source).unwrap() += sent;
                for (index, flow) in flows {
                    used[index].sent_wh += flow.sent_wh;
                    used[index].loss_wh += flow.loss_wh;
                }
                remaining -= low;
            }
            loads.insert(
                port,
                Load {
                    demand_wh: requested,
                    delivered_wh: requested - remaining,
                    unmet_wh: remaining,
                },
            );
        }
        let edges = self
            .edges
            .iter()
            .zip(used)
            .filter(|(_, f)| f.sent_wh != 0)
            .map(|(e, f)| (e.id, f))
            .collect();
        let flow = Flow {
            sources_used,
            loads,
            edges,
        };
        debug_assert!(flow.balanced());
        Ok(flow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::electrical::{ElectricalTopology, Line, LineId};
    use crate::physical::buildings::BuildingRegister;
    use crate::physical::zoning::LandRegister;
    use crate::physical::Topology;

    fn fixture() -> (Topology, BuildingRegister, ElectricalTopology) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let grid = ElectricalTopology::fixture(&sites, &buildings).unwrap();
        (sites, buildings, grid)
    }

    #[test]
    fn radial_limits_losses_and_islands() {
        let (sites, buildings, grid) = fixture();
        let network = RadialNetwork::new(&grid).unwrap();
        let port = grid.inventory().connections[0].port;
        let supply = BTreeMap::from([(BusId(1), 60_000)]);
        let demand = BTreeMap::from([(port, 20_000)]);
        let result = network.allocate(1, &supply, &demand).unwrap();
        assert!(result.balanced());
        assert!(result.loads[&port].delivered_wh < 8000);
        assert!(result.edges.values().map(|v| v.loss_wh).sum::<u64>() > 0);
        assert_eq!(
            network.allocate(0, &supply, &demand),
            Err(FlowError::InvalidHours)
        );
        assert_eq!(
            network.allocate(1, &BTreeMap::from([(BusId(1), 80_001)]), &demand),
            Err(FlowError::SupplyAboveCapacity)
        );
        let mut inv = grid.inventory().clone();
        inv.lines.push(Line {
            id: LineId(99),
            a: BusId(4),
            b: BusId(5),
            max_watts: 1000,
            resistance_milliohms: 10,
        });
        let looped = ElectricalTopology::new(&sites, &buildings, inv).unwrap();
        assert_eq!(RadialNetwork::new(&looped), Err(FlowError::NonRadial));
        let mut inv = grid.inventory().clone();
        inv.lines.retain(|l| l.id != LineId(2));
        inv.protection
            .retain(|p| p.target != Protected::Line(LineId(2)));
        let island = ElectricalTopology::new(&sites, &buildings, inv).unwrap();
        let disconnected = RadialNetwork::new(&island)
            .unwrap()
            .allocate(1, &supply, &demand)
            .unwrap();
        assert_eq!(disconnected.loads[&port].delivered_wh, 0);
        assert!(disconnected.balanced());
    }

    #[test]
    fn matched_flow_evidence() {
        let (_, _, grid) = fixture();
        let network = RadialNetwork::new(&grid).unwrap();
        for hours in [1, 6, 24] {
            for supply_watts in [0, 10_000, 30_000, 60_000] {
                for demand_watts in [4000, 16_000] {
                    let supply = BTreeMap::from([(BusId(1), supply_watts * u64::from(hours))]);
                    let demand: BTreeMap<_, _> = grid
                        .inventory()
                        .connections
                        .iter()
                        .map(|c| (c.port, demand_watts * u64::from(hours)))
                        .collect();
                    let flow = network.allocate(hours, &supply, &demand).unwrap();
                    assert!(flow.balanced());
                    assert_eq!(network.allocate(hours, &supply, &demand).unwrap(), flow);
                    let delivered: u64 = flow.loads.values().map(|l| l.delivered_wh).sum();
                    let losses: u64 = flow.edges.values().map(|e| e.loss_wh).sum();
                    let unmet: u64 = flow.loads.values().map(|l| l.unmet_wh).sum();
                    println!("EL03_ROW hours={hours} supply_watts={supply_watts} demand_watts={demand_watts} delivered_wh={delivered} loss_wh={losses} unmet_wh={unmet} balanced=true replay_equal=true");
                }
            }
        }
    }
}

