//! P01: immutable, versioned physical topology around the social simulation.
use crate::circulation::{HOUSEHOLDS, PRODUCER};
use crate::economy::{AccountId, Reject, SHOP};
use crate::regional::{Config, Input};
use crate::social::SocialWorld;

pub mod buildings;
pub mod damage;
pub mod repairs;
pub mod roads;
pub mod zoning;
use buildings::BuildingRegister;
use damage::{ConditionRegister, Damage, DamageError, Incident};
use roads::RoadGraph;
use zoning::LandRegister;

const MAGIC: &[u8; 8] = b"ORDPHY01";
const ZONING_MAGIC: &[u8; 8] = b"ORDPHY02";
const BUILDING_MAGIC: &[u8; 8] = b"ORDPHY03";
const ROAD_MAGIC: &[u8; 8] = b"ORDPHY04";
const CONDITION_MAGIC: &[u8; 8] = b"ORDPHY05";
const LIMIT: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ParcelId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AssetId(pub u64);

/// Integer metres in the fixture coordinate frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: u32,
    pub y: u32,
}

/// Half-open rectangle: min inclusive, max exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub min: Point,
    pub max: Point,
}

impl Rect {
    pub fn valid(self) -> bool {
        self.min.x < self.max.x && self.min.y < self.max.y
    }

    pub fn contains(self, point: Point) -> bool {
        point.x >= self.min.x
            && point.x < self.max.x
            && point.y >= self.min.y
            && point.y < self.max.y
    }

    pub fn area(self) -> Option<u64> {
        self.valid()
            .then(|| u64::from(self.max.x - self.min.x) * u64::from(self.max.y - self.min.y))
    }

    fn contains_rect(self, other: Self) -> bool {
        other.valid()
            && other.min.x >= self.min.x
            && other.min.y >= self.min.y
            && other.max.x <= self.max.x
            && other.max.y <= self.max.y
    }

    fn overlaps(self, other: Self) -> bool {
        self.min.x < other.max.x
            && other.min.x < self.max.x
            && self.min.y < other.max.y
            && other.min.y < self.max.y
    }

    pub fn shared_edge(self, other: Self) -> u32 {
        if !self.valid() || !other.valid() {
            return 0;
        }
        if self.max.x == other.min.x || other.max.x == self.min.x {
            return self
                .max
                .y
                .min(other.max.y)
                .saturating_sub(self.min.y.max(other.min.y));
        }
        if self.max.y == other.min.y || other.max.y == self.min.y {
            return self
                .max
                .x
                .min(other.max.x)
                .saturating_sub(self.min.x.max(other.min.x));
        }
        0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Parcel {
    pub id: ParcelId,
    pub bounds: Rect,
}

/// Existing account bindings denote locations, not legal ownership.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    Household(AccountId),
    Retail(AccountId),
    Production(AccountId),
    CivicReserve,
    ElectricityReserve,
    WaterReserve,
    JailReserve,
    LogisticsReserve,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asset {
    pub id: AssetId,
    pub parcel: ParcelId,
    pub anchor: Point,
    pub site: Site,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialError {
    InvalidBoundary,
    Capacity,
    InvalidParcel,
    DuplicateParcel,
    Overlap,
    InvalidAsset,
    DuplicateAsset,
    UnknownParcel,
    AnchorOutsideParcel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topology {
    boundary: Rect,
    parcels: Vec<Parcel>,
    assets: Vec<Asset>,
}

impl Topology {
    pub fn new(
        boundary: Rect,
        mut parcels: Vec<Parcel>,
        mut assets: Vec<Asset>,
    ) -> Result<Self, SpatialError> {
        if !boundary.valid() {
            return Err(SpatialError::InvalidBoundary);
        }
        if parcels.len() > LIMIT || assets.len() > LIMIT {
            return Err(SpatialError::Capacity);
        }
        parcels.sort_by_key(|p| p.id);
        assets.sort_by_key(|a| a.id);
        for (i, parcel) in parcels.iter().enumerate() {
            if parcel.id.0 == 0 || !boundary.contains_rect(parcel.bounds) {
                return Err(SpatialError::InvalidParcel);
            }
            for prior in &parcels[..i] {
                if prior.id == parcel.id {
                    return Err(SpatialError::DuplicateParcel);
                }
                if prior.bounds.overlaps(parcel.bounds) {
                    return Err(SpatialError::Overlap);
                }
            }
        }
        for (i, asset) in assets.iter().enumerate() {
            if asset.id.0 == 0 {
                return Err(SpatialError::InvalidAsset);
            }
            if i > 0 && assets[i - 1].id == asset.id {
                return Err(SpatialError::DuplicateAsset);
            }
            let parcel = parcels
                .binary_search_by_key(&asset.parcel, |p| p.id)
                .map_err(|_| SpatialError::UnknownParcel)?;
            if !parcels[parcel].bounds.contains(asset.anchor) {
                return Err(SpatialError::AnchorOutsideParcel);
            }
        }
        Ok(Self {
            boundary,
            parcels,
            assets,
        })
    }

    pub fn fixture() -> Self {
        let boundary = Rect {
            min: Point { x: 0, y: 0 },
            max: Point { x: 400, y: 300 },
        };
        let parcels: Vec<_> = (0..12)
            .map(|i| {
                let x = i % 4 * 100;
                let y = i / 4 * 100;
                Parcel {
                    id: ParcelId(u64::from(i) + 1),
                    bounds: Rect {
                        min: Point { x, y },
                        max: Point {
                            x: x + 100,
                            y: y + 100,
                        },
                    },
                }
            })
            .collect();
        let sites = [
            (1, Site::Household(HOUSEHOLDS[0])),
            (2, Site::Household(HOUSEHOLDS[1])),
            (3, Site::Household(HOUSEHOLDS[2])),
            (4, Site::Retail(SHOP)),
            (8, Site::Production(PRODUCER)),
            (6, Site::CivicReserve),
            (9, Site::ElectricityReserve),
            (10, Site::WaterReserve),
            (7, Site::JailReserve),
            (12, Site::LogisticsReserve),
        ];
        let assets = sites
            .into_iter()
            .enumerate()
            .map(|(i, (parcel, site))| {
                let bounds = parcels[parcel - 1].bounds;
                Asset {
                    id: AssetId(i as u64 + 1),
                    parcel: ParcelId(parcel as u64),
                    anchor: Point {
                        x: bounds.min.x + 50,
                        y: bounds.min.y + 50,
                    },
                    site,
                }
            })
            .collect();
        Self::new(boundary, parcels, assets).expect("valid P01 fixture")
    }

    pub fn boundary(&self) -> Rect {
        self.boundary
    }

    pub fn parcels(&self) -> &[Parcel] {
        &self.parcels
    }

    pub fn assets(&self) -> &[Asset] {
        &self.assets
    }

    pub fn parcel(&self, id: ParcelId) -> Option<&Parcel> {
        let index = self.parcels.binary_search_by_key(&id, |p| p.id).ok()?;
        Some(&self.parcels[index])
    }

    pub fn asset(&self, id: AssetId) -> Option<&Asset> {
        let index = self.assets.binary_search_by_key(&id, |a| a.id).ok()?;
        Some(&self.assets[index])
    }

    pub fn parcel_at(&self, point: Point) -> Option<ParcelId> {
        self.parcels
            .iter()
            .find(|p| p.bounds.contains(point))
            .map(|p| p.id)
    }

    pub fn neighbors(&self, id: ParcelId) -> Option<Vec<ParcelId>> {
        let parcel = self.parcel(id)?;
        Some(
            self.parcels
                .iter()
                .filter(|p| p.id != id && parcel.bounds.shared_edge(p.bounds) > 0)
                .map(|p| p.id)
                .collect(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalWorld {
    social: SocialWorld,
    topology: Topology,
    land: Option<LandRegister>,
    buildings: Option<BuildingRegister>,
    roads: Option<RoadGraph>,
    condition: Option<ConditionRegister>,
}

impl PhysicalWorld {
    pub fn new(config: Config, seed: u64) -> Result<Self, Reject> {
        Ok(Self {
            social: SocialWorld::with_support(config, seed)?,
            topology: Topology::fixture(),
            land: None,
            buildings: None,
            roads: None,
            condition: None,
        })
    }

    pub fn with_zoning(config: Config, seed: u64) -> Result<Self, Reject> {
        let mut world = Self::new(config, seed)?;
        world.land = Some(LandRegister::fixture());
        Ok(world)
    }

    pub fn with_buildings(config: Config, seed: u64) -> Result<Self, Reject> {
        let mut world = Self::with_zoning(config, seed)?;
        world.buildings = Some(BuildingRegister::fixture(
            &world.topology,
            world.land.as_ref().unwrap(),
        ));
        Ok(world)
    }

    pub fn with_roads(config: Config, seed: u64) -> Result<Self, Reject> {
        let mut world = Self::with_buildings(config, seed)?;
        world.roads = Some(RoadGraph::fixture(
            &world.topology,
            world.buildings.as_ref().unwrap(),
        ));
        Ok(world)
    }

    pub fn with_condition(config: Config, seed: u64) -> Result<Self, Reject> {
        let mut world = Self::with_roads(config, seed)?;
        world.condition = Some(ConditionRegister::fixture(
            world.buildings.as_ref().unwrap(),
            world.roads.as_ref().unwrap(),
        ));
        Ok(world)
    }

    pub fn condition(&self) -> Option<&ConditionRegister> {
        self.condition.as_ref()
    }

    pub fn damage(&mut self, command: Damage) -> Result<Incident, DamageError> {
        self.condition
            .as_mut()
            .ok_or(DamageError::Disabled)?
            .damage(command)
    }

    pub fn roads(&self) -> Option<&RoadGraph> {
        self.roads.as_ref()
    }

    /// Administrative building register, not real-time presence.
    pub fn buildings(&self) -> Option<&BuildingRegister> {
        self.buildings.as_ref()
    }

    /// Administrative land register, not an agent-facing knowledge interface.
    pub fn land(&self) -> Option<&LandRegister> {
        self.land.as_ref()
    }

    /// Private administrative inspection, not an agent's knowledge.
    pub fn topology(&self) -> &Topology {
        &self.topology
    }

    pub fn social(&self) -> &SocialWorld {
        &self.social
    }

    pub fn day(&self) -> u64 {
        self.social.day()
    }

    pub fn apply(&mut self, input: Input) -> Result<(), Reject> {
        self.social.apply(input)?;
        let day = self.social.day();
        if let Some(condition) = &mut self.condition {
            condition.advance_to(day);
        }
        Ok(())
    }

    pub fn snapshot(&self) -> Vec<u8> {
        if let Some(condition) = &self.condition {
            let inner = self.social.snapshot();
            let mut bytes = CONDITION_MAGIC.to_vec();
            bytes.extend((inner.len() as u64).to_le_bytes());
            bytes.extend(inner);
            condition.encode(&mut bytes);
            return bytes;
        }
        let mut bytes = if self.roads.is_some() {
            ROAD_MAGIC.to_vec()
        } else if self.buildings.is_some() {
            BUILDING_MAGIC.to_vec()
        } else if self.land.is_some() {
            ZONING_MAGIC.to_vec()
        } else {
            MAGIC.to_vec()
        };
        bytes.extend(self.social.snapshot());
        bytes
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        if bytes.starts_with(CONDITION_MAGIC) {
            let length = bytes.get(8..16).ok_or(Reject::InvalidSnapshot)?;
            let length = usize::try_from(u64::from_le_bytes(length.try_into().unwrap()))
                .map_err(|_| Reject::InvalidSnapshot)?;
            let end = 16usize.checked_add(length).ok_or(Reject::InvalidSnapshot)?;
            let inner = bytes.get(16..end).ok_or(Reject::InvalidSnapshot)?;
            let journal = bytes.get(end..).ok_or(Reject::InvalidSnapshot)?;
            if !inner.starts_with(b"ORDSOC06") {
                return Err(Reject::InvalidSnapshot);
            }
            let social = SocialWorld::restore(inner)?;
            let topology = Topology::fixture();
            let land = LandRegister::fixture();
            let buildings = BuildingRegister::fixture(&topology, &land);
            let roads = RoadGraph::fixture(&topology, &buildings);
            let condition = ConditionRegister::decode(&buildings, &roads, social.day(), journal)
                .map_err(|_| Reject::InvalidSnapshot)?;
            let world = Self {
                social,
                topology,
                land: Some(land),
                buildings: Some(buildings),
                roads: Some(roads),
                condition: Some(condition),
            };
            if world.snapshot() != bytes {
                return Err(Reject::InvalidSnapshot);
            }
            return Ok(world);
        }
        if bytes.len() < 16 || &bytes[8..16] != b"ORDSOC06" {
            return Err(Reject::InvalidSnapshot);
        }
        let land = match &bytes[..8] {
            magic if magic == MAGIC => None,
            magic if magic == ZONING_MAGIC || magic == BUILDING_MAGIC || magic == ROAD_MAGIC => {
                Some(LandRegister::fixture())
            }
            _ => return Err(Reject::InvalidSnapshot),
        };
        let social = SocialWorld::restore(&bytes[8..])?;
        let topology = Topology::fixture();
        let buildings = if &bytes[..8] == BUILDING_MAGIC || &bytes[..8] == ROAD_MAGIC {
            Some(BuildingRegister::fixture(&topology, land.as_ref().unwrap()))
        } else {
            None
        };
        let roads = if &bytes[..8] == ROAD_MAGIC {
            Some(RoadGraph::fixture(&topology, buildings.as_ref().unwrap()))
        } else {
            None
        };
        let world = Self {
            social,
            topology,
            land,
            buildings,
            roads,
            condition: None,
        };
        if world.snapshot() != bytes {
            return Err(Reject::InvalidSnapshot);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_identity_and_geometry() {
        let t = Topology::fixture();
        assert_eq!(t.parcels().len(), 12);
        assert_eq!(t.assets().len(), 10);
        assert_eq!(t.boundary().area(), Some(120_000));
        let areas: u64 = t.parcels().iter().map(|p| p.bounds.area().unwrap()).sum();
        assert_eq!(areas, 120_000);
        assert_eq!(t.parcel_at(Point { x: 0, y: 0 }), Some(ParcelId(1)));
        assert_eq!(t.parcel_at(Point { x: 100, y: 0 }), Some(ParcelId(2)));
        assert_eq!(t.parcel_at(Point { x: 400, y: 0 }), None);
        assert_eq!(t.parcel_at(Point { x: 399, y: 299 }), Some(ParcelId(12)));
        assert_eq!(
            t.neighbors(ParcelId(1)),
            Some(vec![ParcelId(2), ParcelId(5)])
        );
        assert_eq!(
            t.neighbors(ParcelId(6)),
            Some(vec![ParcelId(2), ParcelId(5), ParcelId(7), ParcelId(10)])
        );
        assert_eq!(t.neighbors(ParcelId(0)), None);
        assert!(t.asset(AssetId(0)).is_none());
        for (i, account) in HOUSEHOLDS.into_iter().enumerate() {
            assert_eq!(
                t.asset(AssetId(i as u64 + 1)).unwrap().site,
                Site::Household(account)
            );
        }
        assert_eq!(t.asset(AssetId(4)).unwrap().site, Site::Retail(SHOP));
        assert_eq!(
            t.asset(AssetId(5)).unwrap().site,
            Site::Production(PRODUCER)
        );
        for asset in t.assets() {
            assert_eq!(t.parcel_at(asset.anchor), Some(asset.parcel));
        }
        let mut parcels = t.parcels().to_vec();
        let mut assets = t.assets().to_vec();
        parcels.reverse();
        assets.reverse();
        assert_eq!(Topology::new(t.boundary(), parcels, assets).unwrap(), t);
    }

    #[test]
    fn rejects_invalid_topology() {
        let t = Topology::fixture();
        let boundary = t.boundary();
        let mut parcels = t.parcels().to_vec();
        let mut assets = t.assets().to_vec();
        assert_eq!(
            Topology::new(boundary, vec![parcels[0]; LIMIT + 1], vec![]),
            Err(SpatialError::Capacity)
        );
        assert_eq!(
            Topology::new(
                Rect {
                    min: boundary.max,
                    max: boundary.min
                },
                vec![],
                vec![]
            ),
            Err(SpatialError::InvalidBoundary)
        );
        parcels[0].id = ParcelId(0);
        assert_eq!(
            Topology::new(boundary, parcels.clone(), assets.clone()),
            Err(SpatialError::InvalidParcel)
        );
        parcels = t.parcels().to_vec();
        parcels[1].id = parcels[0].id;
        assert_eq!(
            Topology::new(boundary, parcels.clone(), assets.clone()),
            Err(SpatialError::DuplicateParcel)
        );
        parcels = t.parcels().to_vec();
        parcels[1].bounds.min.x -= 1;
        assert_eq!(
            Topology::new(boundary, parcels.clone(), assets.clone()),
            Err(SpatialError::Overlap)
        );
        parcels = t.parcels().to_vec();
        parcels[0].bounds.max.x = 401;
        assert_eq!(
            Topology::new(boundary, parcels.clone(), assets.clone()),
            Err(SpatialError::InvalidParcel)
        );
        parcels = t.parcels().to_vec();
        assets[0].parcel = ParcelId(99);
        assert_eq!(
            Topology::new(boundary, parcels.clone(), assets.clone()),
            Err(SpatialError::UnknownParcel)
        );
        assets = t.assets().to_vec();
        assets[0].anchor.x = 100;
        assert_eq!(
            Topology::new(boundary, parcels.clone(), assets.clone()),
            Err(SpatialError::AnchorOutsideParcel)
        );
        assets = t.assets().to_vec();
        assets[1].id = assets[0].id;
        assert_eq!(
            Topology::new(boundary, parcels.clone(), assets),
            Err(SpatialError::DuplicateAsset)
        );
        assets = t.assets().to_vec();
        assets[0].id = AssetId(0);
        assert_eq!(
            Topology::new(boundary, parcels, assets),
            Err(SpatialError::InvalidAsset)
        );
    }

    #[test]
    fn envelope_rejection_and_atomicity() {
        let config = Config::default();
        let mut world = PhysicalWorld::new(config, 42).unwrap();
        world.apply(Input::Advance(30)).unwrap();
        let before = world.clone();
        assert!(world.apply(Input::SupplyCapacity(13)).is_err());
        assert!(world.apply(Input::Advance(366)).is_err());
        assert_eq!(world, before);
        let bytes = world.snapshot();
        assert_eq!(PhysicalWorld::restore(&bytes).unwrap(), world);
        assert!(PhysicalWorld::restore(&bytes[..15]).is_err());
        let mut invalid = bytes.clone();
        invalid[0] ^= 1;
        assert!(PhysicalWorld::restore(&invalid).is_err());
        let mut trailing = bytes;
        trailing.push(0);
        assert!(PhysicalWorld::restore(&trailing).is_err());
        let mut old = MAGIC.to_vec();
        old.extend(SocialWorld::with_beliefs(config, 42).unwrap().snapshot());
        assert!(PhysicalWorld::restore(&old).is_err());
    }

    #[test]
    fn matched_physical_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = PhysicalWorld::new(config, seed).unwrap();
                        let mut baseline = SocialWorld::with_support(config, seed).unwrap();
                        let topology = Topology::fixture();
                        for day in 1..=days {
                            if shock && (day == 31 || day == 61) {
                                let capacity = if day == 31 { 3 } else { 12 };
                                world.apply(Input::SupplyCapacity(capacity)).unwrap();
                                baseline.apply(Input::SupplyCapacity(capacity)).unwrap();
                            }
                            world.apply(Input::Advance(1)).unwrap();
                            baseline.apply(Input::Advance(1)).unwrap();
                            assert_eq!(world.social(), &baseline);
                            assert_eq!(world.topology(), &topology);
                            assert_eq!(world.day(), day);
                            if day == days / 2 {
                                let restored = PhysicalWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        let snapshot = world.snapshot();
                        assert_eq!(&snapshot[..8], MAGIC);
                        assert_eq!(&snapshot[8..], baseline.snapshot());
                        assert_eq!(PhysicalWorld::restore(&snapshot).unwrap(), world);
                        let edges: usize = topology
                            .parcels()
                            .iter()
                            .map(|p| topology.neighbors(p.id).unwrap().len())
                            .sum::<usize>()
                            / 2;
                        assert_eq!(edges, 17);
                        println!(
                            "P01_ROW seed={seed} reserve={reserve} days={days} shock={shock} parcels=12 assets=10 edges={edges} area=120000 snapshot_bytes={} social_equal=true replay_equal=true topology_equal=true",
                            snapshot.len()
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod review;
