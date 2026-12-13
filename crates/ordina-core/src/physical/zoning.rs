//! P02: immutable legal title and municipal land-use eligibility.
use super::ParcelId;
use crate::circulation::{HOUSEHOLDS, PRODUCER};
use crate::economy::{AccountId, SHOP};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    Account(AccountId),
    Municipality,
}

impl Holder {
    pub fn known(self) -> bool {
        match self {
            Self::Municipality => true,
            Self::Account(a) => HOUSEHOLDS.contains(&a) || a == SHOP || a == PRODUCER,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Residential,
    Commercial,
    Production,
    Civic,
    Utility,
    Logistics,
    Vacant,
}

impl Use {
    pub const ALL: [Self; 7] = [
        Self::Residential,
        Self::Commercial,
        Self::Production,
        Self::Civic,
        Self::Utility,
        Self::Logistics,
        Self::Vacant,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Residential,
    Commercial,
    Production,
    Civic,
    Utility,
    Logistics,
    Mixed,
}

impl Zone {
    pub fn allowed(self) -> &'static [Use] {
        match self {
            Self::Residential => &[Use::Residential, Use::Vacant],
            Self::Commercial => &[Use::Commercial, Use::Vacant],
            Self::Production => &[Use::Production, Use::Vacant],
            Self::Civic => &[Use::Civic, Use::Vacant],
            Self::Utility => &[Use::Utility, Use::Vacant],
            Self::Logistics => &[Use::Logistics, Use::Vacant],
            Self::Mixed => &[Use::Residential, Use::Commercial, Use::Vacant],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrdinanceId(pub u64);

pub const REGISTER_RULE: OrdinanceId = OrdinanceId(1);
pub const TITLE_RULE: OrdinanceId = OrdinanceId(2);
pub const ZONE_RULE: OrdinanceId = OrdinanceId(3);
pub const CHANGE_RULE: OrdinanceId = OrdinanceId(4);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandRecord {
    pub parcel: ParcelId,
    pub title: Holder,
    pub zone: Zone,
    pub actual: Use,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    UnknownParcel,
    UnknownApplicant,
    NotTitleHolder,
    ProhibitedUse,
    AlreadyExisting,
    Eligible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub reason: Reason,
    pub ordinance: OrdinanceId,
}

impl Decision {
    fn new(reason: Reason, ordinance: OrdinanceId) -> Self {
        Self { reason, ordinance }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conformity {
    pub parcel: ParcelId,
    pub actual: Use,
    pub zone: Zone,
    pub conforms: bool,
    pub ordinance: OrdinanceId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandRegister {
    records: [LandRecord; 12],
}

impl LandRegister {
    pub fn fixture() -> Self {
        use Holder::{Account, Municipality};
        use Use::Vacant;
        let data = [
            (Account(HOUSEHOLDS[0]), Zone::Residential, Use::Residential),
            (Account(HOUSEHOLDS[1]), Zone::Residential, Use::Residential),
            (Account(HOUSEHOLDS[2]), Zone::Residential, Use::Residential),
            (Account(SHOP), Zone::Commercial, Use::Commercial),
            (Municipality, Zone::Mixed, Vacant),
            (Municipality, Zone::Civic, Vacant),
            (Municipality, Zone::Civic, Vacant),
            (Account(PRODUCER), Zone::Production, Use::Production),
            (Municipality, Zone::Utility, Vacant),
            (Municipality, Zone::Utility, Vacant),
            (Municipality, Zone::Mixed, Vacant),
            (Municipality, Zone::Logistics, Vacant),
        ];
        Self {
            records: std::array::from_fn(|i| {
                let (title, zone, actual) = data[i];
                LandRecord {
                    parcel: ParcelId(i as u64 + 1),
                    title,
                    zone,
                    actual,
                }
            }),
        }
    }

    pub fn records(&self) -> &[LandRecord; 12] {
        &self.records
    }

    pub fn record(&self, id: ParcelId) -> Option<&LandRecord> {
        let i = usize::try_from(id.0.checked_sub(1)?).ok()?;
        self.records.get(i)
    }

    /// Eligibility only, not permit issuance or permission to occupy land.
    pub fn evaluate(&self, applicant: Holder, parcel: ParcelId, proposed: Use) -> Decision {
        let Some(record) = self.record(parcel) else {
            return Decision::new(Reason::UnknownParcel, REGISTER_RULE);
        };
        if !applicant.known() {
            return Decision::new(Reason::UnknownApplicant, REGISTER_RULE);
        }
        if applicant != record.title {
            return Decision::new(Reason::NotTitleHolder, TITLE_RULE);
        }
        if !record.zone.allowed().contains(&proposed) {
            return Decision::new(Reason::ProhibitedUse, ZONE_RULE);
        }
        if proposed == record.actual {
            return Decision::new(Reason::AlreadyExisting, CHANGE_RULE);
        }
        Decision::new(Reason::Eligible, ZONE_RULE)
    }

    pub fn conformity(&self, parcel: ParcelId) -> Option<Conformity> {
        let record = self.record(parcel)?;
        Some(Conformity {
            parcel,
            actual: record.actual,
            zone: record.zone,
            conforms: record.zone.allowed().contains(&record.actual),
            ordinance: ZONE_RULE,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::{PhysicalWorld, Topology};
    use crate::regional::{Config, Input};

    const APPLICANTS: [Holder; 8] = [
        Holder::Municipality,
        Holder::Account(HOUSEHOLDS[0]),
        Holder::Account(HOUSEHOLDS[1]),
        Holder::Account(HOUSEHOLDS[2]),
        Holder::Account(SHOP),
        Holder::Account(PRODUCER),
        Holder::Account(AccountId(0)),
        Holder::Account(AccountId(u64::MAX)),
    ];

    fn counts(land: &LandRegister) -> [u64; 6] {
        let mut counts = [0; 6];
        for parcel in (0..=13).map(ParcelId) {
            for applicant in APPLICANTS {
                for proposed in Use::ALL {
                    let result = land.evaluate(applicant, parcel, proposed);
                    let (index, expected) = match result.reason {
                        Reason::UnknownParcel => (0, REGISTER_RULE),
                        Reason::UnknownApplicant => (1, REGISTER_RULE),
                        Reason::NotTitleHolder => (2, TITLE_RULE),
                        Reason::ProhibitedUse => (3, ZONE_RULE),
                        Reason::AlreadyExisting => (4, CHANGE_RULE),
                        Reason::Eligible => (5, ZONE_RULE),
                    };
                    assert_eq!(result.ordinance, expected);
                    counts[index] += 1;
                }
            }
        }
        counts
    }

    #[test]
    fn title_and_use_are_distinct() {
        let land = LandRegister::fixture();
        let topology = Topology::fixture();
        for (record, parcel) in land.records().iter().zip(topology.parcels()) {
            assert_eq!(record.parcel, parcel.id);
            assert!(record.title.known());
            assert!(land.conformity(parcel.id).unwrap().conforms);
        }
        assert_eq!(land.record(ParcelId(1)).unwrap().title, APPLICANTS[1]);
        assert_eq!(land.record(ParcelId(8)).unwrap().title, APPLICANTS[5]);
        assert_eq!(land.record(ParcelId(7)).unwrap().actual, Use::Vacant);
        assert_eq!(land.record(ParcelId(7)).unwrap().zone, Zone::Civic);
        assert_eq!(land.record(ParcelId(9)).unwrap().actual, Use::Vacant);
        assert_eq!(land.record(ParcelId(9)).unwrap().zone, Zone::Utility);
        assert!(land.conformity(ParcelId(0)).is_none());
        assert!(land.record(ParcelId(u64::MAX)).is_none());
    }

    #[test]
    fn exhaustive_permit_matrix() {
        let land = LandRegister::fixture();
        let before = land.clone();
        assert_eq!(counts(&land), [112, 168, 420, 58, 12, 14]);
        assert_eq!(
            land.evaluate(APPLICANTS[1], ParcelId(1), Use::Production),
            Decision::new(Reason::ProhibitedUse, ZONE_RULE)
        );
        assert_eq!(
            land.evaluate(APPLICANTS[2], ParcelId(1), Use::Residential),
            Decision::new(Reason::NotTitleHolder, TITLE_RULE)
        );
        assert_eq!(
            land.evaluate(Holder::Municipality, ParcelId(5), Use::Commercial),
            Decision::new(Reason::Eligible, ZONE_RULE)
        );
        assert_eq!(
            land.evaluate(Holder::Municipality, ParcelId(7), Use::Civic),
            Decision::new(Reason::Eligible, ZONE_RULE)
        );
        assert_eq!(
            land.evaluate(APPLICANTS[6], ParcelId(0), Use::Civic),
            Decision::new(Reason::UnknownParcel, REGISTER_RULE)
        );
        assert_eq!(
            land.evaluate(APPLICANTS[6], ParcelId(1), Use::Production),
            Decision::new(Reason::UnknownApplicant, REGISTER_RULE)
        );
        assert_eq!(land, before);
    }

    #[test]
    fn version_compatibility_and_atomicity() {
        let config = Config::default();
        let mut world = PhysicalWorld::with_zoning(config, 42).unwrap();
        world.apply(Input::Advance(30)).unwrap();
        let before = world.clone();
        assert!(world.apply(Input::SupplyCapacity(13)).is_err());
        assert!(world.apply(Input::Advance(366)).is_err());
        assert_eq!(world, before);
        let bytes = world.snapshot();
        assert_eq!(&bytes[..8], b"ORDPHY02");
        assert_eq!(PhysicalWorld::restore(&bytes).unwrap(), world);
        assert!(PhysicalWorld::restore(&bytes[..15]).is_err());
        let mut invalid = bytes.clone();
        invalid[0] ^= 1;
        assert!(PhysicalWorld::restore(&invalid).is_err());
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(PhysicalWorld::restore(&trailing).is_err());
        let mut old = PhysicalWorld::new(config, 42).unwrap();
        old.apply(Input::Advance(30)).unwrap();
        assert!(old.land().is_none());
        assert_eq!(&old.snapshot()[..8], b"ORDPHY01");
        assert_eq!(&old.snapshot()[8..], &bytes[8..]);
        assert_eq!(PhysicalWorld::restore(&old.snapshot()).unwrap(), old);
    }

    #[test]
    fn matched_zoning_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = PhysicalWorld::with_zoning(config, seed).unwrap();
                        let mut baseline = PhysicalWorld::new(config, seed).unwrap();
                        let land = LandRegister::fixture();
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
                            assert_eq!(world.land(), Some(&land));
                            assert_eq!(world.day(), day);
                            if day == days / 2 {
                                let restored = PhysicalWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        let snapshot = world.snapshot();
                        assert_eq!(&snapshot[..8], b"ORDPHY02");
                        assert_eq!(&snapshot[8..], &baseline.snapshot()[8..]);
                        assert_eq!(PhysicalWorld::restore(&snapshot).unwrap(), world);
                        let outcomes = counts(&land);
                        assert_eq!(outcomes, [112, 168, 420, 58, 12, 14]);
                        println!(
                            "P02_ROW seed={seed} reserve={reserve} days={days} shock={shock} parcels=12 conformity=12 decisions={outcomes:?} snapshot_bytes={} prior_equal=true land_equal=true replay_equal=true",
                            snapshot.len()
                        );
                    }
                }
            }
        }
    }
}
