//! EL04: abstract protective trips and explicit restoration.
use super::flow::{Flow, RadialNetwork};
use super::{ElectricalTopology, Protected, ProtectionId};
use std::collections::{BTreeMap, BTreeSet};

const COOLDOWN_HOURS: u8 = 2;
const LIMIT: usize = 4096;
const MAGIC: &[u8; 8] = b"ORDELP04";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DeviceState {
    pub open: bool,
    pub fault_present: bool,
    pub cooldown_hours: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtectionError {
    UnknownDevice,
    InvalidState,
    InvalidHours,
    Capacity,
    Overflow,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Fault(ProtectionId),
    Clear(ProtectionId),
    Reset(ProtectionId),
    Observe(u8, BTreeMap<ProtectionId, u64>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtectionWorld {
    topology: ElectricalTopology,
    devices: BTreeMap<ProtectionId, (Protected, u64, DeviceState)>,
    hours: u64,
    journal: Vec<Command>,
}

impl ProtectionWorld {
    pub fn new(topology: &ElectricalTopology) -> Self {
        let devices = topology
            .inventory()
            .protection
            .iter()
            .map(|p| (p.id, (p.target, p.trip_watts, DeviceState::default())))
            .collect();
        Self {
            topology: topology.clone(),
            devices,
            hours: 0,
            journal: Vec::new(),
        }
    }

    pub fn matches_topology(&self, topology: &ElectricalTopology) -> bool {
        &self.topology == topology
    }

    pub fn state(&self, id: ProtectionId) -> Option<DeviceState> {
        self.devices.get(&id).map(|v| v.2)
    }

    pub fn hours(&self) -> u64 {
        self.hours
    }

    pub fn open_targets(&self) -> BTreeSet<Protected> {
        self.devices
            .values()
            .filter(|v| v.2.open)
            .map(|v| v.0)
            .collect()
    }

    pub fn fault(&mut self, id: ProtectionId) -> Result<(), ProtectionError> {
        self.apply(Command::Fault(id))
    }

    pub fn clear_fault(&mut self, id: ProtectionId) -> Result<(), ProtectionError> {
        self.apply(Command::Clear(id))
    }

    pub fn reset(&mut self, id: ProtectionId) -> Result<(), ProtectionError> {
        self.apply(Command::Reset(id))
    }

    /// Observe interval energy on protected devices. Trips affect the next interval.
    pub fn observe(
        &mut self,
        hours: u8,
        measured: BTreeMap<ProtectionId, u64>,
    ) -> Result<(), ProtectionError> {
        self.apply(Command::Observe(hours, measured))
    }

    pub fn observe_flow(&mut self, hours: u8, flow: &Flow) -> Result<(), ProtectionError> {
        let measured = self
            .devices
            .iter()
            .filter_map(|(&id, &(target, _, _))| flow.edges.get(&target).map(|f| (id, f.sent_wh)))
            .collect();
        self.observe(hours, measured)
    }

    pub fn network(&self) -> Result<RadialNetwork, super::flow::FlowError> {
        Ok(RadialNetwork::new(&self.topology)?.without(&self.open_targets()))
    }

    fn apply(&mut self, command: Command) -> Result<(), ProtectionError> {
        if self.journal.len() >= LIMIT {
            return Err(ProtectionError::Capacity);
        }
        match &command {
            Command::Fault(id) | Command::Clear(id) | Command::Reset(id) => {
                let (_, _, state) = self
                    .devices
                    .get_mut(id)
                    .ok_or(ProtectionError::UnknownDevice)?;
                match command {
                    Command::Fault(_) => {
                        if state.fault_present {
                            return Err(ProtectionError::InvalidState);
                        }
                        state.open = true;
                        state.fault_present = true;
                        state.cooldown_hours = COOLDOWN_HOURS;
                    }
                    Command::Clear(_) => {
                        if !state.fault_present {
                            return Err(ProtectionError::InvalidState);
                        }
                        state.fault_present = false;
                    }
                    Command::Reset(_) => {
                        if !state.open || state.fault_present || state.cooldown_hours != 0 {
                            return Err(ProtectionError::InvalidState);
                        }
                        *state = DeviceState::default();
                    }
                    Command::Observe(..) => unreachable!(),
                }
            }
            Command::Observe(hours, measured) => {
                if !(1..=24).contains(hours) {
                    return Err(ProtectionError::InvalidHours);
                }
                let elapsed = self
                    .hours
                    .checked_add(u64::from(*hours))
                    .ok_or(ProtectionError::Overflow)?;
                for id in measured.keys() {
                    let (_, _, state) =
                        self.devices.get(id).ok_or(ProtectionError::UnknownDevice)?;
                    if state.open && measured[id] != 0 {
                        return Err(ProtectionError::InvalidState);
                    }
                }
                for (id, (_, watts, state)) in &mut self.devices {
                    state.cooldown_hours = state.cooldown_hours.saturating_sub(*hours);
                    let wh = measured.get(id).copied().unwrap_or(0);
                    if !state.open && u128::from(wh) >= u128::from(*watts) * u128::from(*hours) {
                        state.open = true;
                        state.cooldown_hours = COOLDOWN_HOURS;
                    }
                }
                self.hours = elapsed;
            }
        }
        self.journal.push(command);
        Ok(())
    }

    pub fn snapshot(&self) -> Vec<u8> {
        fn put(out: &mut Vec<u8>, n: u64) {
            out.extend(n.to_le_bytes());
        }
        let topology = self.topology.canonical_bytes();
        let mut out = MAGIC.to_vec();
        put(&mut out, topology.len() as u64);
        out.extend(topology);
        put(&mut out, self.journal.len() as u64);
        for command in &self.journal {
            match command {
                Command::Fault(id) | Command::Clear(id) | Command::Reset(id) => {
                    out.push(match command {
                        Command::Fault(_) => 0,
                        Command::Clear(_) => 1,
                        _ => 2,
                    });
                    put(&mut out, id.0);
                }
                Command::Observe(hours, measured) => {
                    out.push(3);
                    out.push(*hours);
                    put(&mut out, measured.len() as u64);
                    for (id, wh) in measured {
                        put(&mut out, id.0);
                        put(&mut out, *wh);
                    }
                }
            }
        }
        out
    }

    pub fn restore(topology: &ElectricalTopology, bytes: &[u8]) -> Result<Self, ProtectionError> {
        let invalid = ProtectionError::Snapshot;
        if !bytes.starts_with(MAGIC) {
            return Err(invalid);
        }
        let mut rest = &bytes[8..];
        fn word(rest: &mut &[u8]) -> Result<u64, ProtectionError> {
            let data = rest.get(..8).ok_or(ProtectionError::Snapshot)?;
            let value = u64::from_le_bytes(data.try_into().unwrap());
            *rest = &rest[8..];
            Ok(value)
        }
        fn byte(rest: &mut &[u8]) -> Result<u8, ProtectionError> {
            let (&value, tail) = rest.split_first().ok_or(ProtectionError::Snapshot)?;
            *rest = tail;
            Ok(value)
        }
        let len = usize::try_from(word(&mut rest)?).map_err(|_| invalid)?;
        let canonical = topology.canonical_bytes();
        if rest.get(..len) != Some(canonical.as_slice()) {
            return Err(invalid);
        }
        rest = &rest[len..];
        let count = word(&mut rest)?;
        if count > LIMIT as u64 {
            return Err(invalid);
        }
        let mut world = Self::new(topology);
        for _ in 0..count {
            let command = match byte(&mut rest)? {
                0 => Command::Fault(ProtectionId(word(&mut rest)?)),
                1 => Command::Clear(ProtectionId(word(&mut rest)?)),
                2 => Command::Reset(ProtectionId(word(&mut rest)?)),
                3 => {
                    let hours = byte(&mut rest)?;
                    let n = word(&mut rest)?;
                    if n > world.devices.len() as u64 {
                        return Err(invalid);
                    }
                    let mut measured = BTreeMap::new();
                    for _ in 0..n {
                        let id = ProtectionId(word(&mut rest)?);
                        let wh = word(&mut rest)?;
                        if measured.insert(id, wh).is_some() {
                            return Err(invalid);
                        }
                    }
                    Command::Observe(hours, measured)
                }
                _ => return Err(invalid),
            };
            world.apply(command).map_err(|_| invalid)?;
        }
        if !rest.is_empty() || world.snapshot() != bytes {
            return Err(invalid);
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::electrical::BusId;
    use crate::physical::buildings::BuildingRegister;
    use crate::physical::zoning::LandRegister;
    use crate::physical::Topology;

    fn fixture() -> ElectricalTopology {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        ElectricalTopology::fixture(&sites, &buildings).unwrap()
    }

    #[test]
    fn faults_isolate_until_clear_cooldown_and_reset() {
        let grid = fixture();
        let mut p = ProtectionWorld::new(&grid);
        let id = ProtectionId(2);
        let port = grid.inventory().connections[0].port;
        let supply = BTreeMap::from([(BusId(1), 60_000)]);
        let demand = BTreeMap::from([(port, 10_000)]);
        let before = p.network().unwrap().allocate(1, &supply, &demand).unwrap();
        assert!(before.loads[&port].delivered_wh > 0);
        p.fault(id).unwrap();
        let isolated = p.network().unwrap().allocate(1, &supply, &demand).unwrap();
        assert_eq!(isolated.loads[&port].delivered_wh, 0);
        let saved = p.clone();
        assert_eq!(p.reset(id), Err(ProtectionError::InvalidState));
        assert_eq!(p, saved);
        p.clear_fault(id).unwrap();
        assert_eq!(p.reset(id), Err(ProtectionError::InvalidState));
        p.observe(2, BTreeMap::new()).unwrap();
        p.reset(id).unwrap();
        assert_eq!(
            p.network().unwrap().allocate(1, &supply, &demand).unwrap(),
            before
        );
        assert_eq!(ProtectionWorld::restore(&grid, &p.snapshot()).unwrap(), p);
    }

    #[test]
    fn threshold_trips_and_rejection_are_deterministic() {
        let grid = fixture();
        let mut p = ProtectionWorld::new(&grid);
        let device = grid.inventory().protection[0];
        p.observe(1, BTreeMap::from([(device.id, device.trip_watts - 1)]))
            .unwrap();
        assert!(!p.state(device.id).unwrap().open);
        p.observe(1, BTreeMap::from([(device.id, device.trip_watts)]))
            .unwrap();
        assert!(p.state(device.id).unwrap().open);
        let before = p.clone();
        assert_eq!(
            p.observe(1, BTreeMap::from([(device.id, 1)])),
            Err(ProtectionError::InvalidState)
        );
        assert_eq!(p, before);
        let mut bytes = p.snapshot();
        bytes.push(0);
        assert_eq!(
            ProtectionWorld::restore(&grid, &bytes),
            Err(ProtectionError::Snapshot)
        );
    }

    #[test]
    fn matched_outage_evidence() {
        let grid = fixture();
        for hours in [1, 6, 24] {
            for id in [1, 2, 3, 4] {
                for fault in [false, true] {
                    let mut p = ProtectionWorld::new(&grid);
                    let device = ProtectionId(id);
                    let port = grid.inventory().connections[0].port;
                    let supply = BTreeMap::from([(BusId(1), 60_000 * u64::from(hours))]);
                    let demand = BTreeMap::from([(port, 4000 * u64::from(hours))]);
                    if fault {
                        p.fault(device).unwrap();
                    }
                    let flow = p
                        .network()
                        .unwrap()
                        .allocate(hours, &supply, &demand)
                        .unwrap();
                    assert!(flow.balanced());
                    p.observe_flow(hours, &flow).unwrap();
                    if fault {
                        p.clear_fault(device).unwrap();
                    }
                    p.observe(2, BTreeMap::new()).unwrap();
                    if fault {
                        p.reset(device).unwrap();
                    }
                    assert_eq!(ProtectionWorld::restore(&grid, &p.snapshot()).unwrap(), p);
                    println!("EL04_ROW hours={hours} device={id} fault={fault} delivered_wh={} open={} replay_equal=true",
                        flow.loads[&port].delivered_wh, p.open_targets().len());
                }
            }
        }
    }
}
