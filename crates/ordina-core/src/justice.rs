//! CJ01: synthetic nonfatal incident candidates and property authorization.
pub mod evidence;
pub mod process;
pub mod reintegration;
pub mod reporting;
pub mod sanctions;
pub mod workload;

#[cfg(test)]
mod review;

use crate::economy::AccountId;
use crate::physical::buildings::{BuildingId, BuildingRegister};
use crate::physical::zoning::{Holder, LandRegister};
use crate::physical::ParcelId;
use crate::social::{Resident, ResidentId};
use std::collections::{BTreeMap, BTreeSet};

const LIMIT: usize = 2048;

macro_rules! id_type {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(pub u64);
    };
}
id_type!(IncidentId);
id_type!(ItemId);
id_type!(GrantId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Property {
    Parcel(ParcelId),
    Building(BuildingId),
    Item(ItemId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub id: ItemId,
    pub parcel: ParcelId,
    pub owner: Holder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Enter,
    Handle,
    Alter,
    Dispute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mischief,
    Damage,
    Theft,
    Trespass,
    Fighting,
}

impl Kind {
    fn accepts(self, action: Action, property: Property) -> bool {
        match self {
            Self::Mischief | Self::Damage => action == Action::Alter,
            Self::Theft => action == Action::Handle && matches!(property, Property::Item(_)),
            Self::Trespass => action == Action::Enter && !matches!(property, Property::Item(_)),
            Self::Fighting => {
                action == Action::Dispute
                    && matches!(property, Property::Parcel(_) | Property::Building(_))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grant {
    pub id: GrantId,
    pub issuer: Holder,
    pub resident: ResidentId,
    pub property: Property,
    pub action: Action,
    pub from: u64,
    /// Exclusive end tick.
    pub until: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub id: IncidentId,
    pub tick: u64,
    pub resident: ResidentId,
    pub property: Property,
    pub kind: Kind,
    pub action: Action,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Authorization {
    Owner,
    Grant(GrantId),
    NoGrant,
    NotApplicable,
}

/// A classification of synthetic input, without a finding of guilt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    pub candidate: Candidate,
    pub parcel: ParcelId,
    pub authorization: Authorization,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Resident,
    Property,
    Grant,
    Action,
    Duplicate,
    Time,
    Capacity,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Register {
    owners: BTreeMap<Property, (ParcelId, Holder)>,
    residents: BTreeMap<ResidentId, AccountId>,
    grants: BTreeMap<GrantId, Grant>,
    records: BTreeMap<IncidentId, Record>,
    history: Vec<Candidate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    owners: BTreeMap<Property, (ParcelId, Holder)>,
    residents: BTreeMap<ResidentId, AccountId>,
    grants: BTreeMap<GrantId, Grant>,
    history: Vec<Candidate>,
}

impl Register {
    pub fn new(
        land: &LandRegister,
        buildings: &BuildingRegister,
        residents: &[Resident],
        items: &[Item],
        grants: &[Grant],
    ) -> Result<Self, Error> {
        if items.len() > 256 || grants.len() > 256 || residents.len() > 256 {
            return Err(Error::Config);
        }
        let mut owners = BTreeMap::new();
        for r in land.records() {
            owners.insert(Property::Parcel(r.parcel), (r.parcel, r.title));
        }
        for b in buildings.buildings() {
            let r = land.record(b.parcel).ok_or(Error::Property)?;
            owners.insert(Property::Building(b.id), (b.parcel, r.title));
        }
        for item in items {
            if item.id.0 == 0
                || !item.owner.known()
                || land.record(item.parcel).is_none()
                || owners
                    .insert(Property::Item(item.id), (item.parcel, item.owner))
                    .is_some()
            {
                return Err(Error::Config);
            }
        }
        let mut people = BTreeMap::new();
        for r in residents {
            if r.id.0 == 0
                || !Holder::Account(r.household).known()
                || people.insert(r.id, r.household).is_some()
            {
                return Err(Error::Config);
            }
        }
        let mut permissions = BTreeMap::new();
        for &g in grants {
            if g.id.0 == 0
                || g.from >= g.until
                || !people.contains_key(&g.resident)
                || !owners
                    .get(&g.property)
                    .is_some_and(|(_, owner)| *owner == g.issuer)
                || g.action == Action::Dispute
                || permissions.insert(g.id, g).is_some()
            {
                return Err(Error::Grant);
            }
        }
        Ok(Self {
            owners,
            residents: people,
            grants: permissions,
            records: BTreeMap::new(),
            history: Vec::new(),
        })
    }

    pub fn has_resident(&self, id: ResidentId) -> bool {
        self.residents.contains_key(&id)
    }

    pub fn records(&self) -> &BTreeMap<IncidentId, Record> {
        &self.records
    }

    /// Authorization concerns the specified property action. A candidate is
    /// supplied by the simulation, and its label does not establish an offense.
    pub fn record(&mut self, candidate: Candidate) -> Result<Record, Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::Capacity);
        }
        if candidate.id.0 == 0 || self.records.contains_key(&candidate.id) {
            return Err(Error::Duplicate);
        }
        if self.history.last().is_some_and(|c| c.tick > candidate.tick) {
            return Err(Error::Time);
        }
        let household = *self
            .residents
            .get(&candidate.resident)
            .ok_or(Error::Resident)?;
        let &(parcel, owner) = self
            .owners
            .get(&candidate.property)
            .ok_or(Error::Property)?;
        if !candidate.kind.accepts(candidate.action, candidate.property) {
            return Err(Error::Action);
        }
        let authorization = if candidate.action == Action::Dispute {
            Authorization::NotApplicable
        } else if owner == Holder::Account(household) {
            Authorization::Owner
        } else if let Some(grant) = self.grants.values().find(|g| {
            g.resident == candidate.resident
                && g.property == candidate.property
                && g.action == candidate.action
                && g.from <= candidate.tick
                && candidate.tick < g.until
        }) {
            Authorization::Grant(grant.id)
        } else {
            Authorization::NoGrant
        };
        let record = Record {
            candidate,
            parcel,
            authorization,
        };
        self.records.insert(candidate.id, record);
        self.history.push(candidate);
        Ok(record)
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: 1,
            owners: self.owners.clone(),
            residents: self.residents.clone(),
            grants: self.grants.clone(),
            history: self.history.clone(),
        }
    }

    /// Restore against the same validated property and resident register.
    pub fn restore(genesis: &Self, snapshot: &Snapshot) -> Result<Self, Error> {
        if snapshot.version != 1
            || !genesis.history.is_empty()
            || snapshot.history.len() > LIMIT
            || genesis.owners != snapshot.owners
            || genesis.residents != snapshot.residents
            || genesis.grants != snapshot.grants
        {
            return Err(Error::Snapshot);
        }
        let mut world = genesis.clone();
        for &candidate in &snapshot.history {
            world.record(candidate).map_err(|_| Error::Snapshot)?;
        }
        if world.snapshot() != *snapshot {
            return Err(Error::Snapshot);
        }
        Ok(world)
    }

    pub fn parcels(&self) -> BTreeSet<ParcelId> {
        self.owners.values().map(|&(parcel, _)| parcel).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::{buildings::BuildingRegister, Topology};
    use crate::regional::Config;
    use crate::social::SocialWorld;

    fn fixture() -> (Register, Vec<Resident>) {
        let sites = Topology::fixture();
        let land = LandRegister::fixture();
        let buildings = BuildingRegister::fixture(&sites, &land);
        let social = SocialWorld::new(Config::default(), 0).unwrap();
        let residents = social.residents().to_vec();
        let owner = Holder::Account(residents[0].household);
        let item = Item {
            id: ItemId(1),
            parcel: ParcelId(1),
            owner,
        };
        let grants: Vec<_> = [
            (Property::Parcel(ParcelId(1)), Action::Alter),
            (Property::Parcel(ParcelId(1)), Action::Enter),
            (Property::Item(ItemId(1)), Action::Handle),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (property, action))| Grant {
            id: GrantId(i as u64 + 1),
            issuer: owner,
            resident: residents[1].id,
            property,
            action,
            from: 10,
            until: 20,
        })
        .collect();
        let register = Register::new(&land, &buildings, &residents, &[item], &grants).unwrap();
        (register, residents)
    }

    #[test]
    fn authorization_and_replay() {
        let (genesis, residents) = fixture();
        let mut register = genesis.clone();
        let candidate = Candidate {
            id: IncidentId(1),
            tick: 10,
            resident: residents[1].id,
            property: Property::Item(ItemId(1)),
            kind: Kind::Theft,
            action: Action::Handle,
        };
        assert_eq!(
            register.record(candidate).unwrap().authorization,
            Authorization::Grant(GrantId(3))
        );
        let before = register.clone();
        assert_eq!(register.record(candidate), Err(Error::Duplicate));
        assert_eq!(register, before);
        let expired = Candidate {
            id: IncidentId(2),
            tick: 20,
            ..candidate
        };
        assert_eq!(
            register.record(expired).unwrap().authorization,
            Authorization::NoGrant
        );
        assert_eq!(
            Register::restore(&genesis, &register.snapshot()).unwrap(),
            register
        );
        assert_eq!(
            register.record(Candidate {
                id: IncidentId(3),
                tick: 9,
                ..candidate
            }),
            Err(Error::Time)
        );
    }

    #[test]
    fn matched_incident_evidence() {
        let (genesis, residents) = fixture();
        let cases = [
            (Kind::Mischief, Action::Alter, Property::Parcel(ParcelId(1))),
            (Kind::Damage, Action::Alter, Property::Parcel(ParcelId(1))),
            (Kind::Theft, Action::Handle, Property::Item(ItemId(1))),
            (Kind::Trespass, Action::Enter, Property::Parcel(ParcelId(1))),
            (
                Kind::Fighting,
                Action::Dispute,
                Property::Parcel(ParcelId(1)),
            ),
        ];
        for (kind, action, property) in cases {
            for resident in &residents {
                for tick in [10, 20] {
                    let mut register = genesis.clone();
                    let record = register
                        .record(Candidate {
                            id: IncidentId(1),
                            tick,
                            resident: resident.id,
                            property,
                            kind,
                            action,
                        })
                        .unwrap();
                    if kind == Kind::Fighting {
                        assert_eq!(record.authorization, Authorization::NotApplicable);
                    }
                    assert_eq!(
                        Register::restore(&genesis, &register.snapshot()).unwrap(),
                        register
                    );
                    println!("CJ01_ROW kind={kind:?} resident={} tick={tick} authorization={:?} replay_equal=true",
                        resident.id.0, record.authorization);
                }
            }
        }
    }
}
