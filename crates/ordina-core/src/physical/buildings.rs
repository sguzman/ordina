//! P03: fixed building geometry, occupancy assignments and inert service ports.
use super::zoning::{Holder, LandRegister, Use};
use super::{AssetId, ParcelId, Point, Rect, Site, Topology, LIMIT};
use crate::circulation::HOUSEHOLDS;
use crate::economy::AccountId;
use crate::social::ResidentId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct BuildingId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PortId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Utility {
    Electricity,
    PotableWater,
    Wastewater,
}

impl Utility {
    pub const ALL: [Self; 3] = [Self::Electricity, Self::PotableWater, Self::Wastewater];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Building {
    pub id: BuildingId,
    pub site: AssetId,
    pub parcel: ParcelId,
    pub footprint: Rect,
    pub access: Point,
    pub use_kind: Use,
    pub operator: AccountId,
    pub capacity: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HomeAssignment {
    pub resident: ResidentId,
    pub household: AccountId,
    pub building: BuildingId,
}

/// A point for a future network connection; it supplies no service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port {
    pub id: PortId,
    pub building: BuildingId,
    pub utility: Utility,
    pub point: Point,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingError {
    CapacityLimit,
    InvalidBuilding,
    DuplicateBuilding,
    DuplicateSite,
    UnknownSite,
    UnknownParcel,
    SiteMismatch,
    InvalidFootprint,
    Overlap,
    InvalidAccess,
    InvalidUse,
    InvalidOperator,
    UnknownBuilding,
    UnknownResident,
    DuplicateResident,
    MissingResident,
    HouseholdMismatch,
    OccupancyExceeded,
    InvalidPort,
    DuplicatePort,
    DuplicateUtility,
    InvalidPortPoint,
    MissingUtility,
}

/// Only the two included edges of the half-open rectangle qualify.
fn included_edge(rect: Rect, point: Point) -> bool {
    rect.contains(point) && (point.x == rect.min.x || point.y == rect.min.y)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingRegister {
    buildings: Vec<Building>,
    homes: Vec<HomeAssignment>,
    ports: Vec<Port>,
}

impl BuildingRegister {
    pub fn new(
        topology: &Topology,
        land: &LandRegister,
        mut buildings: Vec<Building>,
        mut homes: Vec<HomeAssignment>,
        mut ports: Vec<Port>,
    ) -> Result<Self, BuildingError> {
        if buildings.len() > LIMIT || homes.len() > LIMIT || ports.len() > LIMIT * 3 {
            return Err(BuildingError::CapacityLimit);
        }
        buildings.sort_by_key(|b| b.id);
        homes.sort_by_key(|h| h.resident);
        ports.sort_by_key(|p| p.id);
        for (i, building) in buildings.iter().enumerate() {
            if building.id.0 == 0 || building.capacity == 0 {
                return Err(BuildingError::InvalidBuilding);
            }
            let parcel = topology
                .parcel(building.parcel)
                .ok_or(BuildingError::UnknownParcel)?;
            let site = topology
                .asset(building.site)
                .ok_or(BuildingError::UnknownSite)?;
            if site.parcel != building.parcel {
                return Err(BuildingError::SiteMismatch);
            }
            if !parcel.bounds.contains_rect(building.footprint)
                || !building.footprint.contains(site.anchor)
            {
                return Err(BuildingError::InvalidFootprint);
            }
            if !included_edge(building.footprint, building.access) {
                return Err(BuildingError::InvalidAccess);
            }
            let (use_kind, operator) = match site.site {
                Site::Household(a) => (Use::Residential, a),
                Site::Retail(a) => (Use::Commercial, a),
                Site::Production(a) => (Use::Production, a),
                _ => return Err(BuildingError::InvalidUse),
            };
            let record = land
                .record(building.parcel)
                .ok_or(BuildingError::UnknownParcel)?;
            if building.use_kind != use_kind
                || record.actual != use_kind
                || !record.zone.allowed().contains(&use_kind)
            {
                return Err(BuildingError::InvalidUse);
            }
            if !Holder::Account(operator).known() || building.operator != operator {
                return Err(BuildingError::InvalidOperator);
            }
            for prior in &buildings[..i] {
                if prior.id == building.id {
                    return Err(BuildingError::DuplicateBuilding);
                }
                if prior.site == building.site {
                    return Err(BuildingError::DuplicateSite);
                }
                if prior.footprint.overlaps(building.footprint) {
                    return Err(BuildingError::Overlap);
                }
            }
        }
        for (i, home) in homes.iter().enumerate() {
            let index = home
                .resident
                .0
                .checked_sub(1)
                .and_then(|n| usize::try_from(n).ok())
                .filter(|&n| n < HOUSEHOLDS.len())
                .ok_or(BuildingError::UnknownResident)?;
            if i > 0 && homes[i - 1].resident == home.resident {
                return Err(BuildingError::DuplicateResident);
            }
            let building = buildings
                .iter()
                .find(|b| b.id == home.building)
                .ok_or(BuildingError::UnknownBuilding)?;
            if building.use_kind != Use::Residential {
                return Err(BuildingError::InvalidUse);
            }
            if home.household != HOUSEHOLDS[index] || building.operator != home.household {
                return Err(BuildingError::HouseholdMismatch);
            }
            let count = homes[..=i]
                .iter()
                .filter(|h| h.building == building.id)
                .count();
            if count > usize::from(building.capacity) {
                return Err(BuildingError::OccupancyExceeded);
            }
        }
        if homes.len() != HOUSEHOLDS.len() {
            return Err(BuildingError::MissingResident);
        }
        for (i, port) in ports.iter().enumerate() {
            if port.id.0 == 0 {
                return Err(BuildingError::InvalidPort);
            }
            let building = buildings
                .iter()
                .find(|b| b.id == port.building)
                .ok_or(BuildingError::UnknownBuilding)?;
            if !included_edge(building.footprint, port.point) {
                return Err(BuildingError::InvalidPortPoint);
            }
            for prior in &ports[..i] {
                if prior.id == port.id {
                    return Err(BuildingError::DuplicatePort);
                }
                if prior.building == port.building && prior.utility == port.utility {
                    return Err(BuildingError::DuplicateUtility);
                }
            }
        }
        for building in &buildings {
            for utility in Utility::ALL {
                if !ports
                    .iter()
                    .any(|p| p.building == building.id && p.utility == utility)
                {
                    return Err(BuildingError::MissingUtility);
                }
            }
        }
        Ok(Self {
            buildings,
            homes,
            ports,
        })
    }

    pub fn fixture(topology: &Topology, land: &LandRegister) -> Self {
        // Deliberately small footprints, not final town architecture.
        let dimensions = [
            (20, 16, 4),
            (20, 16, 4),
            (20, 16, 4),
            (30, 24, 12),
            (40, 30, 16),
        ];
        let mut buildings = Vec::new();
        let mut ports = Vec::new();
        let mut homes = Vec::new();
        for (i, (width, depth, capacity)) in dimensions.into_iter().enumerate() {
            let site = topology
                .asset(AssetId(i as u64 + 1))
                .expect("P03 fixture site");
            let (use_kind, operator) = match site.site {
                Site::Household(a) => (Use::Residential, a),
                Site::Retail(a) => (Use::Commercial, a),
                Site::Production(a) => (Use::Production, a),
                _ => unreachable!("P03 fixture site kind"),
            };
            let id = BuildingId(i as u64 + 1);
            let footprint = Rect {
                min: Point {
                    x: site.anchor.x - width / 2,
                    y: site.anchor.y - depth / 2,
                },
                max: Point {
                    x: site.anchor.x + width / 2,
                    y: site.anchor.y + depth / 2,
                },
            };
            buildings.push(Building {
                id,
                site: site.id,
                parcel: site.parcel,
                footprint,
                access: Point {
                    x: site.anchor.x,
                    y: footprint.min.y,
                },
                use_kind,
                operator,
                capacity,
            });
            if i < HOUSEHOLDS.len() {
                homes.push(HomeAssignment {
                    resident: ResidentId(i as u64 + 1),
                    household: operator,
                    building: id,
                });
            }
            for (j, utility) in Utility::ALL.into_iter().enumerate() {
                ports.push(Port {
                    id: PortId((i * 3 + j + 1) as u64),
                    building: id,
                    utility,
                    point: Point {
                        x: footprint.min.x,
                        y: footprint.min.y + 2 + j as u32 * 3,
                    },
                });
            }
        }
        Self::new(topology, land, buildings, homes, ports).expect("valid P03 fixture")
    }

    pub fn buildings(&self) -> &[Building] {
        &self.buildings
    }

    pub fn homes(&self) -> &[HomeAssignment] {
        &self.homes
    }

    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    pub fn building(&self, id: BuildingId) -> Option<&Building> {
        self.buildings.iter().find(|b| b.id == id)
    }

    pub fn home(&self, id: ResidentId) -> Option<&HomeAssignment> {
        self.homes.iter().find(|h| h.resident == id)
    }

    pub fn occupants(&self, id: BuildingId) -> Option<usize> {
        self.building(id)?;
        Some(self.homes.iter().filter(|h| h.building == id).count())
    }

    pub fn port(&self, building: BuildingId, utility: Utility) -> Option<&Port> {
        self.ports
            .iter()
            .find(|p| p.building == building && p.utility == utility)
    }

    pub fn access(&self, building: BuildingId) -> Option<Point> {
        self.building(building).map(|b| b.access)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::PhysicalWorld;
    use crate::regional::{Config, Input};

    #[test]
    fn geometry_and_bindings() {
        let t = Topology::fixture();
        let land = LandRegister::fixture();
        let r = BuildingRegister::fixture(&t, &land);
        assert_eq!(r.buildings().len(), 5);
        assert_eq!(r.homes().len(), 3);
        assert_eq!(r.ports().len(), 15);
        assert_eq!(
            r.buildings()
                .iter()
                .map(|b| b.footprint.area().unwrap())
                .sum::<u64>(),
            2880
        );
        assert_eq!(
            r.buildings()
                .iter()
                .map(|b| u64::from(b.capacity))
                .sum::<u64>(),
            40
        );
        for b in r.buildings() {
            assert_eq!(r.access(b.id), Some(b.access));
            assert!(included_edge(b.footprint, b.access));
            assert_ne!(land.record(b.parcel).unwrap().actual, Use::Vacant);
            assert!(r.occupants(b.id).unwrap() <= usize::from(b.capacity));
            for utility in Utility::ALL {
                assert!(included_edge(
                    b.footprint,
                    r.port(b.id, utility).unwrap().point
                ));
            }
        }
        for (i, h) in r.homes().iter().enumerate() {
            assert_eq!(h.household, HOUSEHOLDS[i]);
            assert_eq!(r.home(h.resident), Some(h));
            assert_eq!(r.occupants(h.building), Some(1));
        }
        assert_eq!(r.occupants(BuildingId(4)), Some(0));
        assert_eq!(r.occupants(BuildingId(5)), Some(0));
        assert!(r.home(ResidentId(0)).is_none());
        assert!(r.access(BuildingId(0)).is_none());
        let mut b = r.buildings().to_vec();
        let mut h = r.homes().to_vec();
        let mut p = r.ports().to_vec();
        b.reverse();
        h.reverse();
        p.reverse();
        assert_eq!(BuildingRegister::new(&t, &land, b, h, p).unwrap(), r);
    }

    #[test]
    fn rejects_invalid_buildings_and_assignments() {
        let t = Topology::fixture();
        let land = LandRegister::fixture();
        let r = BuildingRegister::fixture(&t, &land);
        let check = |b, h, p| BuildingRegister::new(&t, &land, b, h, p);
        let b = || r.buildings().to_vec();
        let h = || r.homes().to_vec();
        let p = || r.ports().to_vec();
        let mut bad = b();
        bad[0].capacity = 0;
        assert_eq!(check(bad, h(), p()), Err(BuildingError::InvalidBuilding));
        let mut bad = b();
        bad[1].id = bad[0].id;
        assert_eq!(check(bad, h(), p()), Err(BuildingError::DuplicateBuilding));
        let mut bad = b();
        let mut copy = bad[0];
        copy.id = BuildingId(99);
        bad.push(copy);
        assert_eq!(check(bad, h(), p()), Err(BuildingError::DuplicateSite));
        let mut bad = b();
        bad[0].site = AssetId(99);
        assert_eq!(check(bad, h(), p()), Err(BuildingError::UnknownSite));
        let mut bad = b();
        bad[0].parcel = ParcelId(99);
        assert_eq!(check(bad, h(), p()), Err(BuildingError::UnknownParcel));
        let mut bad = b();
        bad[0].parcel = ParcelId(2);
        assert_eq!(check(bad, h(), p()), Err(BuildingError::SiteMismatch));
        let mut bad = b();
        bad[0].footprint.max.x = 101;
        assert_eq!(check(bad, h(), p()), Err(BuildingError::InvalidFootprint));
        let mut bad = b();
        bad[0].access.x = bad[0].footprint.max.x;
        assert_eq!(check(bad, h(), p()), Err(BuildingError::InvalidAccess));
        let mut bad = b();
        bad[0].use_kind = Use::Production;
        assert_eq!(check(bad, h(), p()), Err(BuildingError::InvalidUse));
        let mut bad = b();
        bad[0].operator = AccountId(99);
        assert_eq!(check(bad, h(), p()), Err(BuildingError::InvalidOperator));
        let mut bad = h();
        bad[0].resident = ResidentId(99);
        assert_eq!(check(b(), bad, p()), Err(BuildingError::UnknownResident));
        let mut bad = h();
        bad[1].resident = bad[0].resident;
        assert_eq!(check(b(), bad, p()), Err(BuildingError::DuplicateResident));
        let mut bad = h();
        bad[0].building = BuildingId(99);
        assert_eq!(check(b(), bad, p()), Err(BuildingError::UnknownBuilding));
        let mut bad = h();
        bad[0].building = BuildingId(4);
        assert_eq!(check(b(), bad, p()), Err(BuildingError::InvalidUse));
        let mut bad = h();
        bad[0].building = BuildingId(2);
        assert_eq!(check(b(), bad, p()), Err(BuildingError::HouseholdMismatch));
        let mut bad = h();
        bad.pop();
        assert_eq!(check(b(), bad, p()), Err(BuildingError::MissingResident));
    }

    #[test]
    fn rejects_invalid_ports() {
        let t = Topology::fixture();
        let land = LandRegister::fixture();
        let r = BuildingRegister::fixture(&t, &land);
        let check =
            |p| BuildingRegister::new(&t, &land, r.buildings().to_vec(), r.homes().to_vec(), p);
        let mut bad = r.ports().to_vec();
        bad[0].id = PortId(0);
        assert_eq!(check(bad), Err(BuildingError::InvalidPort));
        let mut bad = r.ports().to_vec();
        bad[1].id = bad[0].id;
        assert_eq!(check(bad), Err(BuildingError::DuplicatePort));
        let mut bad = r.ports().to_vec();
        bad[1].utility = bad[0].utility;
        assert_eq!(check(bad), Err(BuildingError::DuplicateUtility));
        let mut bad = r.ports().to_vec();
        bad[0].building = BuildingId(99);
        assert_eq!(check(bad), Err(BuildingError::UnknownBuilding));
        let mut bad = r.ports().to_vec();
        bad[0].point.x += 1;
        assert_eq!(check(bad), Err(BuildingError::InvalidPortPoint));
        let mut bad = r.ports().to_vec();
        bad.pop();
        assert_eq!(check(bad), Err(BuildingError::MissingUtility));
    }

    #[test]
    fn envelope_and_atomicity() {
        let config = Config::default();
        let mut world = PhysicalWorld::with_buildings(config, 42).unwrap();
        world.apply(Input::Advance(30)).unwrap();
        let before = world.clone();
        assert!(world.apply(Input::SupplyCapacity(13)).is_err());
        assert!(world.apply(Input::Advance(366)).is_err());
        assert_eq!(world, before);
        let bytes = world.snapshot();
        assert_eq!(&bytes[..8], b"ORDPHY03");
        assert_eq!(PhysicalWorld::restore(&bytes).unwrap(), world);
        assert!(PhysicalWorld::restore(&bytes[..15]).is_err());
        let mut invalid = bytes.clone();
        invalid[0] ^= 1;
        assert!(PhysicalWorld::restore(&invalid).is_err());
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(PhysicalWorld::restore(&trailing).is_err());
        for mut old in [
            PhysicalWorld::new(config, 42).unwrap(),
            PhysicalWorld::with_zoning(config, 42).unwrap(),
        ] {
            old.apply(Input::Advance(30)).unwrap();
            assert!(old.buildings().is_none());
            assert_eq!(&old.snapshot()[8..], &bytes[8..]);
            assert_eq!(PhysicalWorld::restore(&old.snapshot()).unwrap(), old);
        }
    }

    #[test]
    fn matched_building_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = PhysicalWorld::with_buildings(config, seed).unwrap();
                        let mut baseline = PhysicalWorld::with_zoning(config, seed).unwrap();
                        let register = world.buildings().unwrap().clone();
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
                            assert_eq!(world.buildings(), Some(&register));
                            assert_eq!(world.day(), day);
                            for resident in world.social().residents() {
                                assert_eq!(
                                    register.home(resident.id).unwrap().household,
                                    resident.household
                                );
                            }
                            if day == days / 2 {
                                let restored = PhysicalWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        let snapshot = world.snapshot();
                        assert_eq!(&snapshot[..8], b"ORDPHY03");
                        assert_eq!(&snapshot[8..], &baseline.snapshot()[8..]);
                        assert_eq!(PhysicalWorld::restore(&snapshot).unwrap(), world);
                        println!(
                            "P03_ROW seed={seed} reserve={reserve} days={days} shock={shock} buildings=5 homes=3 ports=15 area=2880 capacity=40 snapshot_bytes={} prior_equal=true buildings_equal=true replay_equal=true",
                            snapshot.len()
                        );
                    }
                }
            }
        }
    }
}
