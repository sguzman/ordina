//! P04: immutable orthogonal road graph and read-only journey feasibility.
use super::buildings::{Building, BuildingId, BuildingRegister};
use super::{Point, Rect, Topology};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RoadNodeId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RoadEdgeId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadNode {
    pub id: RoadNodeId,
    pub point: Point,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    Corridor,
    Approach,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadEdge {
    pub id: RoadEdgeId,
    pub a: RoadNodeId,
    pub b: RoadNodeId,
    pub kind: EdgeKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TravelMode {
    Walking,
    ServiceVehicle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoadError {
    Capacity,
    InvalidNode,
    InvalidEdge,
    UnknownNode,
    UnknownEdge,
    Intersection,
    BuildingIntrusion,
    InvalidEntrance,
    InvalidGateway,
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub nodes: Vec<RoadNodeId>,
    pub edges: Vec<RoadEdgeId>,
    pub metres: u64,
    pub seconds: u64,
}

impl Route {
    pub fn fits(&self, budget_seconds: u64) -> bool {
        self.seconds <= budget_seconds
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadGraph {
    nodes: Vec<RoadNode>,
    edges: Vec<RoadEdge>,
    entrances: Vec<(BuildingId, RoadNodeId)>,
    gateway: RoadNodeId,
}

fn closed_contains(r: Rect, p: Point) -> bool {
    p.x >= r.min.x && p.x <= r.max.x && p.y >= r.min.y && p.y <= r.max.y
}

fn segment(a: Point, b: Point) -> Rect {
    Rect {
        min: Point {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
        },
        max: Point {
            x: a.x.max(b.x),
            y: a.y.max(b.y),
        },
    }
}

fn length(a: Point, b: Point) -> u64 {
    u64::from(a.x.abs_diff(b.x)) + u64::from(a.y.abs_diff(b.y))
}

fn duration(metres: u64, kind: EdgeKind, mode: TravelMode) -> u64 {
    let speed = match (kind, mode) {
        (_, TravelMode::Walking) => 1,
        (EdgeKind::Corridor, TravelMode::ServiceVehicle) => 5,
        (EdgeKind::Approach, TravelMode::ServiceVehicle) => 2,
    };
    metres.div_ceil(speed)
}

impl RoadGraph {
    pub fn new(
        boundary: Rect,
        buildings: &[Building],
        mut nodes: Vec<RoadNode>,
        mut edges: Vec<RoadEdge>,
        mut entrances: Vec<(BuildingId, RoadNodeId)>,
        gateway: RoadNodeId,
    ) -> Result<Self, RoadError> {
        if nodes.len() > 256 || edges.len() > 1024 || entrances.len() > 256 {
            return Err(RoadError::Capacity);
        }
        nodes.sort_by_key(|n| n.id);
        edges.sort_by_key(|e| e.id);
        entrances.sort();
        for (i, n) in nodes.iter().enumerate() {
            if !boundary.valid()
                || n.id.0 == 0
                || !closed_contains(boundary, n.point)
                || nodes[..i]
                    .iter()
                    .any(|p| p.id == n.id || p.point == n.point)
            {
                return Err(RoadError::InvalidNode);
            }
        }
        let graph = Self {
            nodes,
            edges,
            entrances,
            gateway,
        };
        let gate = graph.point(gateway).ok_or(RoadError::InvalidGateway)?;
        if gate.x != boundary.min.x
            && gate.x != boundary.max.x
            && gate.y != boundary.min.y
            && gate.y != boundary.max.y
        {
            return Err(RoadError::InvalidGateway);
        }
        let mut segments = Vec::new();
        for (i, edge) in graph.edges.iter().enumerate() {
            let a = graph.point(edge.a).ok_or(RoadError::UnknownNode)?;
            let b = graph.point(edge.b).ok_or(RoadError::UnknownNode)?;
            if edge.id.0 == 0
                || a == b
                || (a.x != b.x && a.y != b.y)
                || graph.edges[..i].iter().any(|e| e.id == edge.id)
            {
                return Err(RoadError::InvalidEdge);
            }
            let s = segment(a, b);
            // Any interior node must split the centreline.
            if graph
                .nodes
                .iter()
                .any(|n| n.id != edge.a && n.id != edge.b && closed_contains(s, n.point))
            {
                return Err(RoadError::Intersection);
            }
            for building in buildings {
                let r = building.footprint;
                let intrusion = if a.x == b.x {
                    a.x > r.min.x && a.x < r.max.x && s.min.y < r.max.y && s.max.y > r.min.y
                } else {
                    a.y > r.min.y && a.y < r.max.y && s.min.x < r.max.x && s.max.x > r.min.x
                };
                if intrusion {
                    return Err(RoadError::BuildingIntrusion);
                }
            }
            for (prior, p) in graph.edges[..i].iter().zip(&segments) {
                let p: &Rect = p;
                let lo = Point {
                    x: s.min.x.max(p.min.x),
                    y: s.min.y.max(p.min.y),
                };
                let hi = Point {
                    x: s.max.x.min(p.max.x),
                    y: s.max.y.min(p.max.y),
                };
                if lo.x <= hi.x && lo.y <= hi.y {
                    let shared = [edge.a, edge.b]
                        .into_iter()
                        .any(|id| id == prior.a || id == prior.b);
                    if lo != hi || !shared {
                        return Err(RoadError::Intersection);
                    }
                }
            }
            segments.push(s);
        }
        if graph.entrances.len() != buildings.len() {
            return Err(RoadError::InvalidEntrance);
        }
        for (i, (building, node)) in graph.entrances.iter().enumerate() {
            if graph.entrances[..i]
                .iter()
                .any(|(b, n)| b == building || n == node)
                || !buildings
                    .iter()
                    .any(|b| b.id == *building && Some(b.access) == graph.point(*node))
            {
                return Err(RoadError::InvalidEntrance);
            }
            let incident: Vec<_> = graph
                .edges
                .iter()
                .filter(|e| e.a == *node || e.b == *node)
                .collect();
            if incident.len() != 1 || incident[0].kind != EdgeKind::Approach {
                return Err(RoadError::InvalidEntrance);
            }
        }
        for edge in &graph.edges {
            if edge.kind == EdgeKind::Approach
                && graph
                    .entrances
                    .iter()
                    .filter(|(_, n)| *n == edge.a || *n == edge.b)
                    .count()
                    != 1
            {
                return Err(RoadError::InvalidEntrance);
            }
        }
        Ok(graph)
    }

    pub fn fixture(topology: &Topology, register: &BuildingRegister) -> Self {
        let buildings = register.buildings();
        let mut points = Vec::new();
        for y in (0..=300).step_by(100) {
            for x in (0..=400).step_by(100) {
                points.push(Point { x, y });
            }
        }
        for b in buildings {
            let parcel = topology.parcel(b.parcel).unwrap();
            points.push(Point {
                x: b.access.x,
                y: parcel.bounds.min.y,
            });
            points.push(b.access);
        }
        points.sort_by_key(|p| (p.y, p.x));
        points.dedup();
        let nodes: Vec<_> = points
            .into_iter()
            .enumerate()
            .map(|(i, point)| RoadNode {
                id: RoadNodeId(i as u64 + 1),
                point,
            })
            .collect();
        let id = |p| nodes.iter().find(|n| n.point == p).unwrap().id;
        let mut edges = Vec::new();
        let mut add = |a, b, kind| {
            edges.push(RoadEdge {
                id: RoadEdgeId(edges.len() as u64 + 1),
                a,
                b,
                kind,
            });
        };
        for y in (0..=300).step_by(100) {
            let row: Vec<_> = nodes.iter().filter(|n| n.point.y == y).collect();
            for pair in row.windows(2) {
                add(pair[0].id, pair[1].id, EdgeKind::Corridor);
            }
        }
        for x in (0..=400).step_by(100) {
            let col: Vec<_> = nodes.iter().filter(|n| n.point.x == x).collect();
            for pair in col.windows(2) {
                add(pair[0].id, pair[1].id, EdgeKind::Corridor);
            }
        }
        let mut entrances = Vec::new();
        for b in buildings {
            let entrance = id(b.access);
            let junction = id(Point {
                x: b.access.x,
                y: topology.parcel(b.parcel).unwrap().bounds.min.y,
            });
            add(junction, entrance, EdgeKind::Approach);
            entrances.push((b.id, entrance));
        }
        let gateway = id(Point { x: 0, y: 0 });
        Self::new(
            topology.boundary(),
            buildings,
            nodes,
            edges,
            entrances,
            gateway,
        )
        .expect("valid P04 fixture")
    }

    pub fn nodes(&self) -> &[RoadNode] {
        &self.nodes
    }

    pub fn edges(&self) -> &[RoadEdge] {
        &self.edges
    }

    pub fn gateway(&self) -> RoadNodeId {
        self.gateway
    }

    pub fn entrance(&self, building: BuildingId) -> Option<RoadNodeId> {
        self.entrances
            .iter()
            .find(|(b, _)| *b == building)
            .map(|(_, node)| *node)
    }

    fn index(&self, id: RoadNodeId) -> Option<usize> {
        self.nodes.binary_search_by_key(&id, |n| n.id).ok()
    }

    pub fn point(&self, id: RoadNodeId) -> Option<Point> {
        Some(self.nodes[self.index(id)?].point)
    }

    /// Dijkstra: settle by (duration, node ID); retain first predecessor on ties.
    /// Inspect incident edges in ascending edge ID order.
    pub fn route(
        &self,
        from: RoadNodeId,
        to: RoadNodeId,
        mode: TravelMode,
        closed: &BTreeSet<RoadEdgeId>,
    ) -> Result<Option<Route>, RoadError> {
        let start = self.index(from).ok_or(RoadError::UnknownNode)?;
        let end = self.index(to).ok_or(RoadError::UnknownNode)?;
        for id in closed {
            if self.edges.binary_search_by_key(id, |e| e.id).is_err() {
                return Err(RoadError::UnknownEdge);
            }
        }
        let mut dist = vec![u64::MAX; self.nodes.len()];
        let mut visited = vec![false; self.nodes.len()];
        let mut prev = vec![None; self.nodes.len()];
        dist[start] = 0;
        while let Some(u) = (0..self.nodes.len())
            .filter(|&i| !visited[i] && dist[i] != u64::MAX)
            .min_by_key(|&i| (dist[i], self.nodes[i].id))
        {
            if u == end {
                break;
            }
            visited[u] = true;
            let node = self.nodes[u];
            for edge in &self.edges {
                if closed.contains(&edge.id) {
                    continue;
                }
                let other = if edge.a == node.id {
                    edge.b
                } else if edge.b == node.id {
                    edge.a
                } else {
                    continue;
                };
                let v = self.index(other).unwrap();
                let cost = duration(length(node.point, self.nodes[v].point), edge.kind, mode);
                let next = dist[u].checked_add(cost).ok_or(RoadError::Overflow)?;
                if next < dist[v] {
                    dist[v] = next;
                    prev[v] = Some((u, edge.id));
                }
            }
        }
        if dist[end] == u64::MAX {
            return Ok(None);
        }
        let mut nodes = vec![to];
        let mut edges = Vec::new();
        let mut metres = 0u64;
        let mut v = end;
        while v != start {
            let (u, edge) = prev[v].expect("reachable node has predecessor");
            metres = metres
                .checked_add(length(self.nodes[u].point, self.nodes[v].point))
                .ok_or(RoadError::Overflow)?;
            edges.push(edge);
            nodes.push(self.nodes[u].id);
            v = u;
        }
        nodes.reverse();
        edges.reverse();
        Ok(Some(Route {
            nodes,
            edges,
            metres,
            seconds: dist[end],
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::PhysicalWorld;
    use crate::regional::{Config, Input};

    fn fixture() -> RoadGraph {
        PhysicalWorld::with_roads(Config::default(), 0)
            .unwrap()
            .roads()
            .unwrap()
            .clone()
    }

    // Independent repeated-relaxation oracle, rather than Dijkstra.
    fn oracle(
        g: &RoadGraph,
        from: RoadNodeId,
        mode: TravelMode,
        closed: &BTreeSet<RoadEdgeId>,
    ) -> Vec<u64> {
        let mut costs = vec![u64::MAX; g.nodes.len()];
        costs[g.index(from).unwrap()] = 0;
        for _ in 1..g.nodes.len() {
            for e in &g.edges {
                if closed.contains(&e.id) {
                    continue;
                }
                let a = g.index(e.a).unwrap();
                let b = g.index(e.b).unwrap();
                let d = duration(length(g.nodes[a].point, g.nodes[b].point), e.kind, mode);
                costs[a] = costs[a].min(costs[b].saturating_add(d));
                costs[b] = costs[b].min(costs[a].saturating_add(d));
            }
        }
        costs
    }

    #[test]
    fn routes_and_closures() {
        let g = fixture();
        assert_eq!((g.nodes.len(), g.edges.len()), (30, 41));
        let mut terminals = vec![g.gateway()];
        terminals.extend((1..=5).map(|n| g.entrance(BuildingId(n)).unwrap()));
        let mut closures = BTreeSet::new();
        for mode in [TravelMode::Walking, TravelMode::ServiceVehicle] {
            for &a in &terminals {
                let costs = oracle(&g, a, mode, &closures);
                for &b in &terminals {
                    let r = g.route(a, b, mode, &closures).unwrap().unwrap();
                    assert_eq!(r.nodes.first(), Some(&a));
                    assert_eq!(r.nodes.last(), Some(&b));
                    assert_eq!(r.nodes.len(), r.edges.len() + 1);
                    let mut metres = 0;
                    let mut seconds = 0;
                    for (pair, id) in r.nodes.windows(2).zip(&r.edges) {
                        let e = g.edges.iter().find(|e| e.id == *id).unwrap();
                        assert!(
                            (e.a == pair[0] && e.b == pair[1])
                                || (e.b == pair[0] && e.a == pair[1])
                        );
                        assert!(!closures.contains(id));
                        let d = length(g.point(pair[0]).unwrap(), g.point(pair[1]).unwrap());
                        metres += d;
                        seconds += duration(d, e.kind, mode);
                    }
                    assert_eq!((r.metres, r.seconds), (metres, seconds));
                    assert_eq!(r.seconds, costs[g.index(b).unwrap()]);
                    assert!(r.fits(r.seconds));
                    if r.seconds > 0 {
                        assert!(!r.fits(r.seconds - 1));
                    }
                    assert_eq!(r, g.route(a, b, mode, &closures).unwrap().unwrap());
                }
            }
        }
        let home = terminals[1];
        let shop = terminals[4];
        let direct = g
            .route(home, shop, TravelMode::Walking, &closures)
            .unwrap()
            .unwrap();
        assert_eq!(direct.metres, 380);
        closures.insert(direct.edges[1]);
        let detour = g
            .route(home, shop, TravelMode::Walking, &closures)
            .unwrap()
            .unwrap();
        assert!(detour.seconds > direct.seconds);
        assert_eq!(
            detour.seconds,
            oracle(&g, home, TravelMode::Walking, &closures)[g.index(shop).unwrap()]
        );
        closures.insert(direct.edges[0]);
        assert_eq!(
            g.route(home, shop, TravelMode::Walking, &closures),
            Ok(None)
        );
        assert_eq!(
            g.route(RoadNodeId(0), shop, TravelMode::Walking, &closures),
            Err(RoadError::UnknownNode)
        );
        closures.insert(RoadEdgeId(0));
        assert_eq!(
            g.route(home, home, TravelMode::Walking, &closures),
            Err(RoadError::UnknownEdge)
        );
    }

    #[test]
    fn rejects_bad_geometry() {
        let world = PhysicalWorld::with_roads(Config::default(), 0).unwrap();
        let g = world.roads().unwrap();
        let boundary = world.topology().boundary();
        let buildings = world.buildings().unwrap().buildings();
        let build = |nodes, edges, entrances, gateway| {
            RoadGraph::new(boundary, buildings, nodes, edges, entrances, gateway)
        };
        let mut nodes = g.nodes.clone();
        nodes[1].point = nodes[0].point;
        assert_eq!(
            build(nodes, g.edges.clone(), g.entrances.clone(), g.gateway),
            Err(RoadError::InvalidNode)
        );
        let mut edges = g.edges.clone();
        edges[0].b = edges[0].a;
        assert_eq!(
            build(g.nodes.clone(), edges, g.entrances.clone(), g.gateway),
            Err(RoadError::InvalidEdge)
        );
        let mut edges = g.edges.clone();
        let mut duplicate = edges[0];
        duplicate.id = RoadEdgeId(999);
        edges.push(duplicate);
        assert_eq!(
            build(g.nodes.clone(), edges, g.entrances.clone(), g.gateway),
            Err(RoadError::Intersection)
        );
        let mut entrances = g.entrances.clone();
        entrances[0].1 = g.gateway;
        assert_eq!(
            build(g.nodes.clone(), g.edges.clone(), entrances, g.gateway),
            Err(RoadError::InvalidEntrance)
        );
        assert_eq!(
            build(
                g.nodes.clone(),
                g.edges.clone(),
                g.entrances.clone(),
                RoadNodeId(0)
            ),
            Err(RoadError::InvalidGateway)
        );
        let mut nodes = g.nodes.clone();
        nodes.push(RoadNode {
            id: RoadNodeId(999),
            point: Point { x: 50, y: 60 },
        });
        let mut edges = g.edges.clone();
        edges.push(RoadEdge {
            id: RoadEdgeId(999),
            a: g.entrance(BuildingId(1)).unwrap(),
            b: RoadNodeId(999),
            kind: EdgeKind::Corridor,
        });
        assert_eq!(
            build(nodes, edges, g.entrances.clone(), g.gateway),
            Err(RoadError::BuildingIntrusion)
        );
    }

    #[test]
    fn matched_road_evidence() {
        let closed = BTreeSet::new();
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = PhysicalWorld::with_roads(config, seed).unwrap();
                        let mut baseline = PhysicalWorld::with_buildings(config, seed).unwrap();
                        let graph = world.roads().unwrap().clone();
                        for day in 1..=days {
                            if shock && (day == 31 || day == 61) {
                                let capacity = if day == 31 { 3 } else { 12 };
                                world.apply(Input::SupplyCapacity(capacity)).unwrap();
                                baseline.apply(Input::SupplyCapacity(capacity)).unwrap();
                            }
                            world.apply(Input::Advance(1)).unwrap();
                            baseline.apply(Input::Advance(1)).unwrap();
                            assert_eq!(world.social(), baseline.social());
                            assert_eq!(world.topology(), baseline.topology());
                            assert_eq!(world.land(), baseline.land());
                            assert_eq!(world.buildings(), baseline.buildings());
                            assert_eq!(world.roads(), Some(&graph));
                            if day == days / 2 {
                                let restored = PhysicalWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        let snapshot = world.snapshot();
                        assert_eq!(&snapshot[..8], b"ORDPHY04");
                        assert_eq!(&snapshot[8..], &baseline.snapshot()[8..]);
                        assert_eq!(PhysicalWorld::restore(&snapshot).unwrap(), world);
                        assert_eq!(
                            PhysicalWorld::restore(&baseline.snapshot()).unwrap(),
                            baseline
                        );
                        assert!(world.apply(Input::SupplyCapacity(13)).is_err());
                        assert_eq!(world.snapshot(), snapshot);
                        let home = graph.entrance(BuildingId(1)).unwrap();
                        let shop = graph.entrance(BuildingId(4)).unwrap();
                        let producer = graph.entrance(BuildingId(5)).unwrap();
                        let journey =
                            |a, b, mode| graph.route(a, b, mode, &closed).unwrap().unwrap();
                        let walk = journey(home, shop, TravelMode::Walking);
                        let vehicle = journey(home, shop, TravelMode::ServiceVehicle);
                        let work = journey(home, producer, TravelMode::Walking);
                        let work_vehicle = journey(home, producer, TravelMode::ServiceVehicle);
                        let supply = journey(graph.gateway(), shop, TravelMode::ServiceVehicle);
                        let supply_walk = journey(graph.gateway(), shop, TravelMode::Walking);
                        let freight =
                            journey(graph.gateway(), producer, TravelMode::ServiceVehicle);
                        let freight_walk = journey(graph.gateway(), producer, TravelMode::Walking);
                        let mask = BTreeSet::from([walk.edges[1]]);
                        let detour = graph
                            .route(home, shop, TravelMode::Walking, &mask)
                            .unwrap()
                            .unwrap();
                        println!("P04_ROW seed={seed} reserve={reserve} days={days} shock={shock} nodes=30 edges=41 home_shop_m={} walk_s={} vehicle_s={} home_producer_walk_s={} home_producer_vehicle_s={} gateway_shop_walk_s={} gateway_shop_vehicle_s={} gateway_producer_walk_s={} gateway_producer_vehicle_s={} detour_s={} snapshot_bytes={} prior_equal=true roads_equal=true replay_equal=true", walk.metres, walk.seconds, vehicle.seconds, work.seconds, work_vehicle.seconds, supply_walk.seconds, supply.seconds, freight_walk.seconds, freight.seconds, detour.seconds, snapshot.len());
                    }
                }
            }
        }
    }
}
