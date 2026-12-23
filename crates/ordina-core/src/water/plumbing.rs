//! WA05: finite indoor potable storage, fixture use and wastewater handoff.
use super::distribution::Flow;
use super::{FixtureId, WaterTopology};
use std::collections::BTreeMap;

const LIMIT: usize = 2048;
const VERSION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub potable_capacity: u64,
    pub wastewater_capacity: u64,
    pub return_permille: u16,
    pub repair_parts: u64,
    pub repair_hours: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Indoor {
    pub potable: u64,
    pub wastewater: u64,
    pub interrupted: bool,
    pub contaminated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Incident {
    Interrupt,
    Contaminate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub hours: u8,
    pub incoming: BTreeMap<FixtureId, u64>,
    pub demand: BTreeMap<FixtureId, u64>,
    pub sewer_accept: BTreeMap<FixtureId, u64>,
    pub incidents: BTreeMap<FixtureId, Incident>,
    /// Repairs complete in ID order before intake and use.
    pub repairs: Vec<FixtureId>,
    pub parts_available: u64,
    pub crew_hours: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Account {
    pub accepted: u64,
    pub refused: u64,
    pub used: u64,
    pub unmet: u64,
    pub returned: u64,
    pub consumed: u64,
    pub sewer: u64,
    pub overflow: u64,
    pub drained: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub fixtures: BTreeMap<FixtureId, Account>,
    pub parts_used: u64,
    pub hours_used: u64,
    pub repairs: Vec<FixtureId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Hours,
    Fixture,
    Capacity,
    Repair,
    Resources,
    Overflow,
    JournalFull,
    Snapshot,
    Flow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plumbing {
    topology: WaterTopology,
    configs: BTreeMap<FixtureId, Config>,
    opening: BTreeMap<FixtureId, Indoor>,
    indoor: BTreeMap<FixtureId, Indoor>,
    parts: u64,
    initial_parts: u64,
    history: Vec<Request>,
}

/// Versioned canonical typed envelope. Maps use ascending fixture IDs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    version: u8,
    topology: Vec<u8>,
    configs: BTreeMap<FixtureId, Config>,
    opening: BTreeMap<FixtureId, Indoor>,
    parts: u64,
    history: Vec<Request>,
}

impl Plumbing {
    pub fn new(
        topology: &WaterTopology,
        configs: BTreeMap<FixtureId, Config>,
        opening: BTreeMap<FixtureId, Indoor>,
        parts: u64,
    ) -> Result<Self, Error> {
        let ids: Vec<_> = topology.inventory().fixtures.iter().map(|f| f.id).collect();
        if ids.iter().copied().ne(configs.keys().copied())
            || configs.keys().ne(opening.keys())
            || configs.values().any(|c| {
                c.potable_capacity == 0
                    || c.return_permille > 1000
                    || c.repair_parts == 0
                    || c.repair_hours == 0
            })
            || opening.iter().any(|(id, v)| {
                v.potable > configs[id].potable_capacity
                    || v.wastewater > configs[id].wastewater_capacity
            })
        {
            return Err(Error::Config);
        }
        Ok(Self {
            topology: topology.clone(),
            configs,
            opening: opening.clone(),
            indoor: opening,
            parts,
            initial_parts: parts,
            history: Vec::new(),
        })
    }

    pub fn indoor(&self) -> &BTreeMap<FixtureId, Indoor> {
        &self.indoor
    }
    pub fn parts(&self) -> u64 {
        self.parts
    }

    /// Extract the measured WA03 handoff. Refused water remains an explicit
    /// reconciliation item for the upstream caller.
    pub fn incoming(flow: &Flow) -> Result<BTreeMap<FixtureId, u64>, Error> {
        if !flow.balanced() {
            return Err(Error::Flow);
        }
        Ok(flow
            .fixtures
            .iter()
            .map(|(&id, f)| (id, f.delivered))
            .collect())
    }

    pub fn step(&mut self, mut request: Request) -> Result<Receipt, Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::JournalFull);
        }
        if !(1..=24).contains(&request.hours) {
            return Err(Error::Hours);
        }
        let known = |id: &FixtureId| self.configs.contains_key(id);
        if request
            .incoming
            .keys()
            .chain(request.demand.keys())
            .chain(request.sewer_accept.keys())
            .chain(request.incidents.keys())
            .chain(request.repairs.iter())
            .any(|id| !known(id))
        {
            return Err(Error::Fixture);
        }
        request.repairs.sort();
        let repairs = request.repairs.clone();
        if repairs.windows(2).any(|p| p[0] == p[1]) {
            return Err(Error::Repair);
        }
        let mut next = self.indoor.clone();
        let mut parts = self.parts;
        let mut receipt = Receipt {
            fixtures: BTreeMap::new(),
            parts_used: 0,
            hours_used: 0,
            repairs: Vec::new(),
        };
        for (&id, incident) in &request.incidents {
            let state = next.get_mut(&id).ok_or(Error::Fixture)?;
            match incident {
                Incident::Interrupt => state.interrupted = true,
                Incident::Contaminate => state.contaminated = true,
            }
        }
        for id in repairs {
            let state = next.get_mut(&id).ok_or(Error::Fixture)?;
            if !state.interrupted && !state.contaminated {
                return Err(Error::Repair);
            }
            let config = self.configs[&id];
            parts = parts
                .checked_sub(config.repair_parts)
                .ok_or(Error::Resources)?;
            receipt.parts_used = receipt
                .parts_used
                .checked_add(config.repair_parts)
                .ok_or(Error::Overflow)?;
            receipt.hours_used = receipt
                .hours_used
                .checked_add(config.repair_hours)
                .ok_or(Error::Overflow)?;
            if receipt.hours_used > request.crew_hours
                || receipt.parts_used > request.parts_available
            {
                return Err(Error::Resources);
            }
            state.interrupted = false;
            state.contaminated = false;
            receipt.repairs.push(id);
        }
        for (&id, state) in &mut next {
            let config = self.configs[&id];
            let fixture = self
                .topology
                .inventory()
                .fixtures
                .iter()
                .find(|f| f.id == id)
                .ok_or(Error::Fixture)?;
            let limit = (u128::from(fixture.liters_per_hour) * u128::from(request.hours))
                .min(u128::from(u64::MAX)) as u64;
            let incoming = request.incoming.get(&id).copied().unwrap_or(0);
            if incoming > limit {
                return Err(Error::Capacity);
            }
            let demand = request.demand.get(&id).copied().unwrap_or(0);
            let mut account = Account::default();
            if state.contaminated && receipt.repairs.contains(&id) {
                return Err(Error::Repair);
            }
            // A repaired contaminated tank is drained below using the incident
            // state recorded before repairs.
            if receipt.repairs.contains(&id)
                && (self.indoor[&id].contaminated
                    || request.incidents.get(&id) == Some(&Incident::Contaminate))
            {
                account.drained = state.potable;
                state.potable = 0;
            }
            if state.interrupted || state.contaminated {
                account.refused = incoming;
            } else {
                account.accepted = incoming.min(config.potable_capacity - state.potable);
                account.refused = incoming - account.accepted;
                state.potable += account.accepted;
                account.used = demand.min(limit).min(state.potable);
                state.potable -= account.used;
            }
            account.unmet = demand - account.used;
            account.returned =
                (u128::from(account.used) * u128::from(config.return_permille) / 1000) as u64;
            account.consumed = account.used - account.returned;
            let waste = u128::from(state.wastewater)
                + u128::from(account.returned)
                + u128::from(account.drained);
            let accept = request
                .sewer_accept
                .get(&id)
                .copied()
                .unwrap_or(0)
                .min(limit);
            account.sewer = waste.min(u128::from(accept)) as u64;
            let left = waste - u128::from(account.sewer);
            state.wastewater = left.min(u128::from(config.wastewater_capacity)) as u64;
            account.overflow =
                u64::try_from(left - u128::from(state.wastewater)).map_err(|_| Error::Overflow)?;
            receipt.fixtures.insert(id, account);
        }
        self.indoor = next;
        self.parts = parts;
        self.history.push(request);
        Ok(receipt)
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            version: VERSION,
            topology: self.topology.canonical_bytes(),
            configs: self.configs.clone(),
            opening: self.opening.clone(),
            parts: self.initial_parts,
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
            snapshot.configs.clone(),
            snapshot.opening.clone(),
            snapshot.parts,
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

    fn fixture() -> (WaterTopology, Plumbing) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let topology = WaterTopology::fixture(&sites, &buildings).unwrap();
        let configs = topology
            .inventory()
            .fixtures
            .iter()
            .map(|f| {
                (
                    f.id,
                    Config {
                        potable_capacity: 1000,
                        wastewater_capacity: 500,
                        return_permille: 800,
                        repair_parts: 2,
                        repair_hours: 3,
                    },
                )
            })
            .collect();
        let opening = topology
            .inventory()
            .fixtures
            .iter()
            .map(|f| {
                (
                    f.id,
                    Indoor {
                        potable: 500,
                        wastewater: 0,
                        interrupted: false,
                        contaminated: false,
                    },
                )
            })
            .collect();
        let world = Plumbing::new(&topology, configs, opening, 4).unwrap();
        (topology, world)
    }

    fn request() -> Request {
        Request {
            hours: 1,
            incoming: BTreeMap::new(),
            demand: BTreeMap::new(),
            sewer_accept: BTreeMap::new(),
            incidents: BTreeMap::new(),
            repairs: Vec::new(),
            parts_available: 0,
            crew_hours: 0,
        }
    }

    #[test]
    fn contamination_repairs_and_replay() {
        let (topology, mut world) = fixture();
        let id = FixtureId(1);
        let mut req = request();
        req.incidents.insert(id, Incident::Contaminate);
        req.demand.insert(id, 100);
        let r = world.step(req).unwrap();
        assert_eq!(r.fixtures[&id].unmet, 100);
        let mut repair = request();
        repair.repairs.push(id);
        let before = world.clone();
        assert_eq!(world.step(repair.clone()), Err(Error::Resources));
        assert_eq!(world, before);
        repair.crew_hours = 3;
        repair.parts_available = 2;
        let r = world.step(repair).unwrap();
        assert_eq!(r.fixtures[&id].drained, 500);
        assert_eq!(r.fixtures[&id].overflow, 0);
        assert_eq!(world.parts(), 2);
        assert_eq!(
            Plumbing::restore(&topology, &world.snapshot()).unwrap(),
            world
        );
    }

    #[test]
    fn matched_plumbing_evidence() {
        for incoming in [0, 500, 2000] {
            for demand in [0, 400, 2000] {
                for sewer in [0, 2000] {
                    for incident in [false, true] {
                        let (topology, mut world) = fixture();
                        let id = FixtureId(1);
                        let mut req = request();
                        req.incoming.insert(id, incoming);
                        req.demand.insert(id, demand);
                        req.sewer_accept.insert(id, sewer);
                        if incident {
                            req.incidents.insert(id, Incident::Interrupt);
                        }
                        let receipt = world.step(req).unwrap();
                        let a = receipt.fixtures[&id];
                        let state = world.indoor()[&id];
                        assert_eq!(incoming, a.accepted + a.refused);
                        assert_eq!(500 + a.accepted, state.potable + a.used);
                        assert_eq!(a.used, a.returned + a.consumed);
                        assert_eq!(a.returned, state.wastewater + a.sewer + a.overflow);
                        assert_eq!(demand, a.used + a.unmet);
                        assert_eq!(
                            Plumbing::restore(&topology, &world.snapshot()).unwrap(),
                            world
                        );
                        println!("WA05_ROW incoming={incoming} demand={demand} sewer={sewer} interrupted={incident} used={} returned={} overflow={} balanced=true replay_equal=true", a.used, a.returned, a.overflow);
                    }
                }
            }
        }
    }
}
