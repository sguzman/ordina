//! EL05: bounded building loads and service through protected distribution.
use super::flow::{Flow, FlowError};
use super::protection::{ProtectionError, ProtectionWorld};
use super::{BusId, ElectricalTopology};
use crate::physical::buildings::PortId;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeviceId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadKind {
    Appliance,
    Motor,
    Pump,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Device {
    pub id: DeviceId,
    pub port: PortId,
    pub kind: LoadKind,
    pub watts: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceError {
    InvalidDevice,
    DuplicateDevice,
    UnknownPort,
    PortCapacity,
    InvalidDuty,
    TopologyMismatch,
    Flow(FlowError),
    Protection(ProtectionError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceService {
    pub requested_wh: u64,
    pub delivered_wh: u64,
    pub unmet_wh: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceReport {
    pub devices: BTreeMap<DeviceId, DeviceService>,
    pub flow: Flow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildingService {
    topology: ElectricalTopology,
    ratings: BTreeMap<PortId, u64>,
    devices: BTreeMap<DeviceId, Device>,
}

impl BuildingService {
    pub fn new(
        topology: &ElectricalTopology,
        ratings: BTreeMap<PortId, u64>,
        devices: Vec<Device>,
    ) -> Result<Self, ServiceError> {
        let ports = &topology.inventory().connections;
        if ratings
            .keys()
            .any(|id| !ports.iter().any(|c| c.port == *id))
        {
            return Err(ServiceError::UnknownPort);
        }
        if ratings.len() != ports.len() || ratings.values().any(|&w| w == 0 || w > 1_000_000_000) {
            return Err(ServiceError::PortCapacity);
        }
        if devices.len() > 1024 {
            return Err(ServiceError::InvalidDevice);
        }
        let mut register = BTreeMap::new();
        let mut installed = BTreeMap::<PortId, u64>::new();
        for device in devices {
            if device.id.0 == 0 || device.watts == 0 {
                return Err(ServiceError::InvalidDevice);
            }
            let rating = ratings.get(&device.port).ok_or(ServiceError::UnknownPort)?;
            let total = installed.entry(device.port).or_default();
            *total = total
                .checked_add(device.watts)
                .ok_or(ServiceError::PortCapacity)?;
            if *total > *rating {
                return Err(ServiceError::PortCapacity);
            }
            if register.insert(device.id, device).is_some() {
                return Err(ServiceError::DuplicateDevice);
            }
        }
        Ok(Self {
            topology: topology.clone(),
            ratings,
            devices: register,
        })
    }

    pub fn fixture(topology: &ElectricalTopology) -> Result<Self, ServiceError> {
        let mut ratings = BTreeMap::new();
        let mut devices = Vec::new();
        for (i, connection) in topology.inventory().connections.iter().enumerate() {
            ratings.insert(connection.port, 8000);
            for (offset, kind, watts) in
                [(1, LoadKind::Appliance, 1500), (2, LoadKind::Motor, 2500)]
            {
                devices.push(Device {
                    id: DeviceId(i as u64 * 3 + offset),
                    port: connection.port,
                    kind,
                    watts,
                });
            }
            if i == 0 {
                devices.push(Device {
                    id: DeviceId(3),
                    port: connection.port,
                    kind: LoadKind::Pump,
                    watts: 3000,
                });
            }
        }
        Self::new(topology, ratings, devices)
    }

    pub fn devices(&self) -> &BTreeMap<DeviceId, Device> {
        &self.devices
    }
    pub fn ratings(&self) -> &BTreeMap<PortId, u64> {
        &self.ratings
    }

    /// Duty is an interval fraction in permille. Missing devices are off.
    /// Port allocation follows EL03; within each port lower device IDs go first.
    pub fn serve(
        &self,
        protection: &mut ProtectionWorld,
        hours: u8,
        supply: &BTreeMap<BusId, u64>,
        duty: &BTreeMap<DeviceId, u16>,
    ) -> Result<ServiceReport, ServiceError> {
        self.serve_prioritized(protection, hours, supply, duty, &BTreeMap::new())
    }

    /// Allocate eligible loads using explicit port priorities.
    pub fn serve_prioritized(
        &self,
        protection: &mut ProtectionWorld,
        hours: u8,
        supply: &BTreeMap<BusId, u64>,
        duty: &BTreeMap<DeviceId, u16>,
        priorities: &BTreeMap<PortId, u8>,
    ) -> Result<ServiceReport, ServiceError> {
        if !protection.matches_topology(&self.topology) {
            return Err(ServiceError::TopologyMismatch);
        }
        if !(1..=24).contains(&hours) {
            return Err(ServiceError::Flow(FlowError::InvalidHours));
        }
        if duty
            .iter()
            .any(|(id, &d)| !self.devices.contains_key(id) || d > 1000)
        {
            return Err(ServiceError::InvalidDuty);
        }
        let mut requests = BTreeMap::new();
        let mut demand = BTreeMap::<PortId, u64>::new();
        for (&id, device) in &self.devices {
            let fraction = u64::from(duty.get(&id).copied().unwrap_or(0));
            let wh = (device.watts * u64::from(hours) * fraction).div_ceil(1000);
            requests.insert(id, wh);
            *demand.entry(device.port).or_default() += wh;
        }
        let network = protection.network().map_err(ServiceError::Flow)?;
        let flow = network
            .allocate_prioritized(hours, supply, &demand, priorities)
            .map_err(ServiceError::Flow)?;
        let mut remaining: BTreeMap<_, _> = flow
            .loads
            .iter()
            .map(|(&p, l)| (p, l.delivered_wh))
            .collect();
        let mut devices = BTreeMap::new();
        for (&id, device) in &self.devices {
            let requested_wh = requests[&id];
            let available = remaining.get_mut(&device.port).unwrap();
            let delivered_wh = requested_wh.min(*available);
            *available -= delivered_wh;
            devices.insert(
                id,
                DeviceService {
                    requested_wh,
                    delivered_wh,
                    unmet_wh: requested_wh - delivered_wh,
                },
            );
        }
        // Trips apply to the next interval. Rejected observations leave protection unchanged.
        protection
            .observe_flow(hours, &flow)
            .map_err(ServiceError::Protection)?;
        Ok(ServiceReport { devices, flow })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::electrical::ProtectionId;
    use crate::physical::buildings::BuildingRegister;
    use crate::physical::zoning::LandRegister;
    use crate::physical::Topology;

    fn fixture() -> (ElectricalTopology, BuildingService) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let grid = ElectricalTopology::fixture(&sites, &buildings).unwrap();
        let service = BuildingService::fixture(&grid).unwrap();
        (grid, service)
    }

    #[test]
    fn pump_and_motor_share_finite_service() {
        let (grid, service) = fixture();
        let mut protection = ProtectionWorld::new(&grid);
        let duty = service.devices().keys().map(|&id| (id, 1000)).collect();
        let supply = BTreeMap::from([(BusId(1), 12_000)]);
        let report = service.serve(&mut protection, 1, &supply, &duty).unwrap();
        assert!(report.flow.balanced());
        assert!(report.devices.values().any(|d| d.unmet_wh > 0));
        assert!(service.devices().values().any(|d| d.kind == LoadKind::Pump));
        for (&port, load) in &report.flow.loads {
            let delivered: u64 = service
                .devices()
                .values()
                .filter(|d| d.port == port)
                .map(|d| report.devices[&d.id].delivered_wh)
                .sum();
            assert_eq!(delivered, load.delivered_wh);
        }
        let before = protection.clone();
        assert_eq!(
            service.serve(
                &mut protection,
                1,
                &supply,
                &BTreeMap::from([(DeviceId(1), 1001)])
            ),
            Err(ServiceError::InvalidDuty)
        );
        assert_eq!(protection, before);
    }

    #[test]
    fn matched_service_evidence() {
        let (grid, service) = fixture();
        for hours in [1, 6, 24] {
            for watts in [0, 10_000, 30_000, 60_000] {
                for fault in [false, true] {
                    let mut protection = ProtectionWorld::new(&grid);
                    if fault {
                        protection.fault(ProtectionId(1)).unwrap();
                    }
                    let duty = service.devices().keys().map(|&id| (id, 750)).collect();
                    let supply = BTreeMap::from([(BusId(1), watts * u64::from(hours))]);
                    let report = service
                        .serve(&mut protection, hours, &supply, &duty)
                        .unwrap();
                    assert!(report.flow.balanced());
                    assert_eq!(
                        ProtectionWorld::restore(&grid, &protection.snapshot()).unwrap(),
                        protection
                    );
                    let delivered: u64 = report.devices.values().map(|d| d.delivered_wh).sum();
                    let unmet: u64 = report.devices.values().map(|d| d.unmet_wh).sum();
                    println!("EL05_ROW hours={hours} supply_watts={watts} fault={fault} delivered_wh={delivered} unmet_wh={unmet} balanced=true replay_equal=true");
                }
            }
        }
    }
}

