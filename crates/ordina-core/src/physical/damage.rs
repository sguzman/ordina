//! P05: deterministic wear and bounded synthetic damage provenance.
use super::buildings::{BuildingId, BuildingRegister};
use super::roads::{RoadEdgeId, RoadGraph};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_CONDITION: u16 = 1000;
pub const INCIDENT_LIMIT: usize = 1024;
const RECORD_BYTES: usize = 27;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    Building(BuildingId),
    Road(RoadEdgeId),
}

impl Target {
    fn daily_wear(self) -> u64 {
        match self {
            Self::Building(_) => 1,
            Self::Road(_) => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Operational,
    Impaired,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Damage {
    pub id: u64,
    pub target: Target,
    pub loss: u16,
}

/// All incidents are explicit synthetic administrative inputs, not attributed crime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Incident {
    pub command: Damage,
    pub day: u64,
    pub before: u16,
    pub after: u16,
}

impl Incident {
    pub fn actual_loss(self) -> u16 {
        self.before - self.after
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageError {
    Disabled,
    UnknownTarget,
    InvalidLoss,
    InvalidId,
    Capacity,
    InvalidHistory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionRegister {
    day: u64,
    conditions: BTreeMap<Target, u16>,
    incidents: Vec<Incident>,
}

impl ConditionRegister {
    pub(super) fn fixture(buildings: &BuildingRegister, roads: &RoadGraph) -> Self {
        let conditions = buildings
            .buildings()
            .iter()
            .map(|b| (Target::Building(b.id), MAX_CONDITION))
            .chain(
                roads
                    .edges()
                    .iter()
                    .map(|e| (Target::Road(e.id), MAX_CONDITION)),
            )
            .collect();
        Self {
            day: 0,
            conditions,
            incidents: Vec::new(),
        }
    }

    pub fn day(&self) -> u64 {
        self.day
    }

    pub fn conditions(&self) -> &BTreeMap<Target, u16> {
        &self.conditions
    }

    pub fn incidents(&self) -> &[Incident] {
        &self.incidents
    }

    pub fn condition(&self, target: Target) -> Option<u16> {
        self.conditions.get(&target).copied()
    }

    pub fn status(&self, target: Target) -> Option<Status> {
        Some(match self.condition(target)? {
            0 => Status::Failed,
            1..=499 => Status::Impaired,
            _ => Status::Operational,
        })
    }

    /// Physical feasibility only; does not affect occupancy or economic production.
    pub fn building_available(&self, id: BuildingId) -> Option<bool> {
        self.status(Target::Building(id))
            .map(|s| s != Status::Failed)
    }

    pub fn failed_roads(&self) -> BTreeSet<RoadEdgeId> {
        self.conditions
            .iter()
            .filter_map(|(target, &value)| match target {
                Target::Road(id) if value == 0 => Some(*id),
                _ => None,
            })
            .collect()
    }

    pub(super) fn advance_to(&mut self, day: u64) {
        let elapsed = day.checked_sub(self.day).expect("monotonic physical day");
        for (target, condition) in &mut self.conditions {
            let wear = elapsed.saturating_mul(target.daily_wear());
            *condition = u64::from(*condition).saturating_sub(wear) as u16;
        }
        self.day = day;
    }

    pub(super) fn damage(&mut self, command: Damage) -> Result<Incident, DamageError> {
        if command.id == 0
            || self
                .incidents
                .last()
                .is_some_and(|last| last.command.id >= command.id)
        {
            return Err(DamageError::InvalidId);
        }
        if command.loss == 0 || command.loss > MAX_CONDITION {
            return Err(DamageError::InvalidLoss);
        }
        if self.incidents.len() >= INCIDENT_LIMIT {
            return Err(DamageError::Capacity);
        }
        let condition = self
            .conditions
            .get_mut(&command.target)
            .ok_or(DamageError::UnknownTarget)?;
        let before = *condition;
        *condition = before.saturating_sub(command.loss);
        let incident = Incident {
            command,
            day: self.day,
            before,
            after: *condition,
        };
        self.incidents.push(incident);
        Ok(incident)
    }

    /// Apply a completed, explicitly funded physical repair.
    pub(super) fn repair(&mut self, target: Target, scope: u16) -> u16 {
        let condition = self
            .conditions
            .get_mut(&target)
            .expect("known repair target");
        let before = *condition;
        *condition = condition.saturating_add(scope).min(MAX_CONDITION);
        *condition - before
    }

    /// Canonical journal: u16 count, then id/day/tag/target/loss, little endian.
    /// Conditions and actual losses are reconstructed, not trusted serialized values.
    pub(super) fn encode(&self, bytes: &mut Vec<u8>) {
        bytes.extend((self.incidents.len() as u16).to_le_bytes());
        for i in &self.incidents {
            bytes.extend(i.command.id.to_le_bytes());
            bytes.extend(i.day.to_le_bytes());
            let (tag, id) = match i.command.target {
                Target::Building(id) => (0, id.0),
                Target::Road(id) => (1, id.0),
            };
            bytes.push(tag);
            bytes.extend(id.to_le_bytes());
            bytes.extend(i.command.loss.to_le_bytes());
        }
    }

    pub(super) fn decode(
        buildings: &BuildingRegister,
        roads: &RoadGraph,
        day: u64,
        bytes: &[u8],
    ) -> Result<Self, DamageError> {
        let count = bytes.get(..2).ok_or(DamageError::InvalidHistory)?;
        let count = usize::from(u16::from_le_bytes(count.try_into().unwrap()));
        if count > INCIDENT_LIMIT || bytes.len() != 2 + count * RECORD_BYTES {
            return Err(DamageError::InvalidHistory);
        }
        let mut state = Self::fixture(buildings, roads);
        for row in bytes[2..].as_chunks::<RECORD_BYTES>().0 {
            let id = u64::from_le_bytes(row[..8].try_into().unwrap());
            let event_day = u64::from_le_bytes(row[8..16].try_into().unwrap());
            let target_id = u64::from_le_bytes(row[17..25].try_into().unwrap());
            let target = match row[16] {
                0 => Target::Building(BuildingId(target_id)),
                1 => Target::Road(RoadEdgeId(target_id)),
                _ => return Err(DamageError::InvalidHistory),
            };
            let loss = u16::from_le_bytes(row[25..27].try_into().unwrap());
            if event_day < state.day || event_day > day {
                return Err(DamageError::InvalidHistory);
            }
            state.advance_to(event_day);
            state.damage(Damage { id, target, loss })?;
        }
        state.advance_to(day);
        Ok(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::roads::TravelMode;
    use crate::physical::PhysicalWorld;
    use crate::regional::{Config, Input};

    fn world() -> PhysicalWorld {
        PhysicalWorld::with_condition(Config::default(), 42).unwrap()
    }

    #[test]
    fn wear_damage_and_atomic_rejection() {
        let mut w = world();
        let building = Target::Building(BuildingId(1));
        let road = Target::Road(RoadEdgeId(1));
        assert_eq!(w.condition().unwrap().conditions().len(), 46);
        w.apply(Input::Advance(250)).unwrap();
        let c = w.condition().unwrap();
        assert_eq!(c.condition(building), Some(750));
        assert_eq!(c.condition(road), Some(500));
        assert_eq!(c.status(road), Some(Status::Operational));
        w.apply(Input::Advance(1)).unwrap();
        assert_eq!(w.condition().unwrap().status(road), Some(Status::Impaired));
        let hit = Damage {
            id: 1,
            target: road,
            loss: 1000,
        };
        let event = w.damage(hit).unwrap();
        assert_eq!((event.day, event.before, event.after), (251, 498, 0));
        assert_eq!(event.actual_loss(), 498);
        let before = w.clone();
        assert_eq!(w.damage(hit), Err(DamageError::InvalidId));
        assert_eq!(
            w.damage(Damage {
                id: 2,
                loss: 0,
                ..hit
            }),
            Err(DamageError::InvalidLoss)
        );
        assert_eq!(
            w.damage(Damage {
                id: 2,
                loss: 1001,
                ..hit
            }),
            Err(DamageError::InvalidLoss)
        );
        assert_eq!(
            w.damage(Damage {
                id: 2,
                target: Target::Building(BuildingId(99)),
                ..hit
            }),
            Err(DamageError::UnknownTarget)
        );
        assert!(w.apply(Input::SupplyCapacity(13)).is_err());
        assert_eq!(w, before);
        w.apply(Input::Advance(114)).unwrap();
        assert_eq!(w.condition().unwrap().condition(road), Some(0));
        assert_eq!(w.condition().unwrap().condition(building), Some(635));
        assert_eq!(PhysicalWorld::restore(&w.snapshot()).unwrap(), w);
    }

    #[test]
    fn failed_assets_and_route_constraints() {
        let mut w = world();
        let g = w.roads().unwrap();
        let home = g.entrance(BuildingId(1)).unwrap();
        let shop = g.entrance(BuildingId(4)).unwrap();
        let route = g
            .route(home, shop, TravelMode::Walking, &BTreeSet::new())
            .unwrap()
            .unwrap();
        let direct = route.edges[1];
        let approach = route.edges[0];
        w.damage(Damage {
            id: 1,
            target: Target::Road(direct),
            loss: 1000,
        })
        .unwrap();
        let mask = w.condition().unwrap().failed_roads();
        let detour = w
            .roads()
            .unwrap()
            .route(home, shop, TravelMode::Walking, &mask)
            .unwrap()
            .unwrap();
        assert_eq!(detour.metres, 680);
        w.damage(Damage {
            id: 2,
            target: Target::Road(approach),
            loss: 1000,
        })
        .unwrap();
        w.damage(Damage {
            id: 3,
            target: Target::Building(BuildingId(4)),
            loss: 1000,
        })
        .unwrap();
        let c = w.condition().unwrap();
        assert_eq!(c.building_available(BuildingId(4)), Some(false));
        assert_eq!(c.building_available(BuildingId(99)), None);
        assert_eq!(
            w.roads()
                .unwrap()
                .route(home, shop, TravelMode::Walking, &c.failed_roads()),
            Ok(None)
        );
        assert_eq!(
            w.roads()
                .unwrap()
                .route(home, shop, TravelMode::Walking, &BTreeSet::new()),
            Ok(Some(route))
        );
    }

    #[test]
    fn canonical_history_and_capacity() {
        let mut a = world();
        let mut b = world();
        let target = Target::Building(BuildingId(1));
        for _ in 0..30 {
            a.apply(Input::Advance(1)).unwrap();
        }
        b.apply(Input::Advance(30)).unwrap();
        let hit = Damage {
            id: 1,
            target,
            loss: 123,
        };
        a.damage(hit).unwrap();
        b.damage(hit).unwrap();
        for _ in 0..60 {
            a.apply(Input::Advance(1)).unwrap();
        }
        b.apply(Input::Advance(60)).unwrap();
        assert_eq!(a, b);
        let bytes = a.snapshot();
        assert_eq!(PhysicalWorld::restore(&bytes).unwrap(), a);
        let start = bytes.len() - RECORD_BYTES;
        for (offset, value) in [(start, 0), (start + 8, 255), (start + 16, 2)] {
            let mut corrupt = bytes.clone();
            corrupt[offset] = value;
            assert!(PhysicalWorld::restore(&corrupt).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(PhysicalWorld::restore(&trailing).is_err());
        assert!(PhysicalWorld::restore(&bytes[..bytes.len() - 1]).is_err());
        for id in 2..=INCIDENT_LIMIT as u64 {
            a.damage(Damage { id, ..hit }).unwrap();
        }
        let before = a.snapshot();
        assert_eq!(
            a.damage(Damage {
                id: u64::MAX,
                ..hit
            }),
            Err(DamageError::Capacity)
        );
        assert_eq!(a.snapshot(), before);
        assert_eq!(PhysicalWorld::restore(&before).unwrap(), a);
        let mut old = PhysicalWorld::with_roads(Config::default(), 42).unwrap();
        assert_eq!(old.damage(hit), Err(DamageError::Disabled));
        assert_eq!(PhysicalWorld::restore(&old.snapshot()).unwrap(), old);
    }

    #[test]
    fn matched_condition_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut w = PhysicalWorld::with_condition(config, seed).unwrap();
                        let mut baseline = PhysicalWorld::with_roads(config, seed).unwrap();
                        let g = w.roads().unwrap();
                        let home = g.entrance(BuildingId(1)).unwrap();
                        let shop = g.entrance(BuildingId(4)).unwrap();
                        let route = g
                            .route(home, shop, TravelMode::Walking, &BTreeSet::new())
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
                                w.damage(Damage {
                                    id: 1,
                                    target: Target::Road(route.edges[1]),
                                    loss: 1000,
                                })
                                .unwrap();
                            }
                            if shock && day == 61 {
                                w.damage(Damage {
                                    id: 2,
                                    target: Target::Building(BuildingId(4)),
                                    loss: 1000,
                                })
                                .unwrap();
                            }
                            assert_eq!(w.social(), baseline.social());
                            assert_eq!(w.topology(), baseline.topology());
                            assert_eq!(w.land(), baseline.land());
                            assert_eq!(w.buildings(), baseline.buildings());
                            assert_eq!(w.roads(), baseline.roads());
                            if day == days / 2 {
                                w = PhysicalWorld::restore(&w.snapshot()).unwrap();
                            }
                        }
                        let snapshot = w.snapshot();
                        assert_eq!(&snapshot[..8], b"ORDPHY05");
                        assert_eq!(PhysicalWorld::restore(&snapshot).unwrap(), w);
                        assert_eq!(
                            PhysicalWorld::restore(&baseline.snapshot()).unwrap(),
                            baseline
                        );
                        let c = w.condition().unwrap();
                        let failed = c.failed_roads();
                        let journey = w
                            .roads()
                            .unwrap()
                            .route(home, shop, TravelMode::Walking, &failed)
                            .unwrap()
                            .unwrap();
                        assert_eq!(journey.metres, if shock { 680 } else { 380 });
                        assert_eq!(c.building_available(BuildingId(4)), Some(!shock));
                        assert_eq!(c.incidents().len(), if shock { 2 } else { 0 });
                        println!("P05_ROW seed={seed} reserve={reserve} days={days} shock={shock} assets=46 incidents={} failed_roads={} shop_available={} home_condition={} road_condition={} walk_m={} snapshot_bytes={} prior_equal=true replay_equal=true", c.incidents().len(), failed.len(), !shock, c.condition(Target::Building(BuildingId(1))).unwrap(), c.condition(Target::Road(route.edges[1])).unwrap(), journey.metres, snapshot.len());
                    }
                }
            }
        }
    }
}
