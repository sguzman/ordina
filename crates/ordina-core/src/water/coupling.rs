//! WA04: explicit EL05 pump power limits water handed to WA03 distribution.
use super::distribution::{self, Distribution, Flow};
use super::supply::{self, Process, Release, Supply};
use super::{Kind, NodeId, PipeId, ValveId};
use crate::electrical::protection::ProtectionWorld;
use crate::electrical::service::{BuildingService, DeviceId, LoadKind, ServiceReport};
use crate::electrical::BusId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub hours: u8,
    pub tank: NodeId,
    pub pump: NodeId,
    pub device: DeviceId,
    pub process: Option<Process>,
    pub liters_per_kwh: u64,
    pub head_mm: u64,
    pub max_liters: u64,
    pub demand: BTreeMap<super::FixtureId, u64>,
    pub closed: BTreeSet<ValveId>,
    pub isolated: BTreeSet<PipeId>,
    pub electric_supply: BTreeMap<BusId, u64>,
    /// Other electrical loads. The selected pump is controlled by this coupling.
    pub duty: BTreeMap<DeviceId, u16>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub electricity: ServiceReport,
    pub water: Flow,
    pub supply: supply::Receipt,
    pub requested_wh: u64,
    pub delivered_wh: u64,
    pub productive_wh: u64,
    pub unused_wh: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Binding,
    Efficiency,
    Isolation,
    Overflow,
    Supply(supply::Error),
    Distribution(distribution::Error),
    Electrical(crate::electrical::service::ServiceError),
}

/// Process, check the upstream path, request power, distribute, then debit only
/// actual water used. All mutable state commits together after successful checks.
pub fn step(
    supply: &mut Supply,
    distribution: &Distribution,
    service: &BuildingService,
    protection: &mut ProtectionWorld,
    request: &Request,
) -> Result<Report, Error> {
    step_prioritized(
        supply,
        distribution,
        service,
        protection,
        request,
        &BTreeMap::new(),
    )
}

/// Couple pump energy with explicitly prioritized fixture allocation.
pub fn step_prioritized(
    supply: &mut Supply,
    distribution: &Distribution,
    service: &BuildingService,
    protection: &mut ProtectionWorld,
    request: &Request,
    priorities: &BTreeMap<super::FixtureId, u8>,
) -> Result<Report, Error> {
    if !(1..=24).contains(&request.hours) || request.liters_per_kwh == 0 {
        return Err(Error::Efficiency);
    }
    if supply.topology() != distribution.topology() {
        return Err(Error::Binding);
    }
    let inv = supply.topology().inventory();
    let node = inv
        .nodes
        .iter()
        .find(|n| n.id == request.pump)
        .ok_or(Error::Binding)?;
    let Kind::Pump {
        liters_per_hour,
        electricity,
    } = node.kind
    else {
        return Err(Error::Binding);
    };
    let device = service
        .devices()
        .get(&request.device)
        .ok_or(Error::Binding)?;
    if device.kind != LoadKind::Pump
        || device.port != electricity
        || request.duty.contains_key(&request.device)
        || !matches!(
            inv.nodes
                .iter()
                .find(|n| n.id == request.tank)
                .map(|n| n.kind),
            Some(Kind::Tank { .. })
        )
    {
        return Err(Error::Binding);
    }
    let mut blocked = request.isolated.clone();
    for valve in &inv.valves {
        if !valve.normally_open || request.closed.contains(&valve.id) {
            blocked.insert(valve.pipe);
        }
    }
    if distribution
        .route(request.tank, request.pump, &blocked)
        .is_none()
    {
        return Err(Error::Isolation);
    }
    let mut next_supply = supply.clone();
    let preflight = next_supply
        .step(supply::Request {
            hours: request.hours,
            process: request.process,
            release: None,
        })
        .map_err(Error::Supply)?;
    let available = next_supply
        .tanks()
        .get(&request.tank)
        .copied()
        .ok_or(Error::Binding)?;
    let pump_limit =
        (u128::from(liters_per_hour) * u128::from(request.hours)).min(u128::from(u64::MAX)) as u64;
    let target = available.min(pump_limit).min(request.max_liters);
    let allocate = |liters| {
        distribution
            .allocate_prioritized(
                &distribution::Request {
                    hours: request.hours,
                    sources: BTreeMap::from([(request.pump, liters)]),
                    head_mm: BTreeMap::from([(request.pump, request.head_mm)]),
                    demand: request.demand.clone(),
                    closed: request.closed.clone(),
                    isolated: request.isolated.clone(),
                },
                priorities,
            )
            .map_err(Error::Distribution)
    };
    // Validate distribution inputs before requesting power.
    let feasible = allocate(target)?;
    if request
        .closed
        .iter()
        .any(|id| !inv.valves.iter().any(|v| v.id == *id))
        || request
            .isolated
            .iter()
            .any(|id| !inv.pipes.iter().any(|p| p.id == *id))
    {
        return Err(Error::Isolation);
    }
    let water_target = feasible.sources_used[&request.pump];
    let efficiency = u128::from(request.liters_per_kwh);
    let needed = (u128::from(water_target) * 1000).div_ceil(efficiency);
    let device_wh = u128::from(device.watts) * u128::from(request.hours);
    let requested_wh = needed.min(device_wh) as u64;
    let duty = if requested_wh == 0 {
        0
    } else {
        (u128::from(requested_wh) * 1000).div_ceil(device_wh) as u16
    };
    let mut duties = request.duty.clone();
    duties.insert(request.device, duty);
    let mut next_protection = protection.clone();
    let electricity = service
        .serve(
            &mut next_protection,
            request.hours,
            &request.electric_supply,
            &duties,
        )
        .map_err(Error::Electrical)?;
    let delivered_wh = electricity.devices[&request.device].delivered_wh;
    let powered_liters =
        (u128::from(delivered_wh) * efficiency / 1000).min(u128::from(u64::MAX)) as u64;
    let water = allocate(water_target.min(powered_liters))?;
    let used = water.sources_used[&request.pump];
    let productive_wh = (u128::from(used) * 1000).div_ceil(efficiency) as u64;
    let unused_wh = delivered_wh
        .checked_sub(productive_wh)
        .ok_or(Error::Overflow)?;
    // Reapply the process and actual release as one interval on the original supply.
    next_supply = supply.clone();
    let receipt = next_supply
        .step(supply::Request {
            hours: request.hours,
            process: request.process,
            release: (used > 0).then_some(Release {
                tank: request.tank,
                outlet: request.pump,
                liters: used,
            }),
        })
        .map_err(Error::Supply)?;
    debug_assert_eq!(receipt.extracted, preflight.extracted);
    debug_assert!(water.balanced() && electricity.flow.balanced() && next_supply.balanced());
    *supply = next_supply;
    *protection = next_protection;
    Ok(Report {
        electricity,
        water,
        supply: receipt,
        requested_wh,
        delivered_wh,
        productive_wh,
        unused_wh,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::electrical::{
        protection::ProtectionWorld, service::BuildingService, ElectricalTopology,
    };
    use crate::physical::{buildings::BuildingRegister, zoning::LandRegister, Topology};
    use crate::water::supply::{Quality, SourceStock, TreatmentPolicy};
    use crate::water::{FixtureId, WaterTopology};

    fn fixture() -> (
        Supply,
        Distribution,
        BuildingService,
        ProtectionWorld,
        Request,
    ) {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let water = WaterTopology::fixture(&sites, &buildings).unwrap();
        let grid = ElectricalTopology::fixture(&sites, &buildings).unwrap();
        let service = BuildingService::fixture(&grid).unwrap();
        let port = match water
            .inventory()
            .nodes
            .iter()
            .find(|n| n.id == NodeId(4))
            .unwrap()
            .kind
        {
            Kind::Pump { electricity, .. } => electricity,
            _ => unreachable!(),
        };
        let device = service
            .devices()
            .values()
            .find(|d| d.port == port && d.kind == LoadKind::Pump)
            .unwrap()
            .id;
        let supply = Supply::new(
            &water,
            BTreeMap::from([(
                NodeId(1),
                SourceStock {
                    liters: 100_000,
                    quality: Quality::Clear,
                },
            )]),
            BTreeMap::from([(
                NodeId(2),
                TreatmentPolicy {
                    accepts: Quality::Turbid,
                    recovery_permille: 900,
                },
            )]),
            BTreeMap::from([(NodeId(3), 50_000)]),
        )
        .unwrap();
        let inv = water.inventory();
        let distribution = Distribution::new(
            &water,
            distribution::Settings {
                elevation_mm: inv
                    .nodes
                    .iter()
                    .filter(|n| n.medium == super::super::Medium::Potable)
                    .map(|n| (n.id, 0))
                    .collect(),
                loss_mm_per_m: inv.pipes.iter().map(|p| (p.id, 1)).collect(),
                leak_permille: inv.pipes.iter().map(|p| (p.id, 100)).collect(),
                minimum_head_mm: 1000,
            },
        )
        .unwrap();
        let request = Request {
            hours: 1,
            tank: NodeId(3),
            pump: NodeId(4),
            device,
            process: None,
            liters_per_kwh: 5000,
            head_mm: 20_000,
            max_liters: 10_000,
            demand: (1..=5).map(|i| (FixtureId(i), 2000)).collect(),
            closed: BTreeSet::new(),
            isolated: BTreeSet::new(),
            electric_supply: BTreeMap::from([(BusId(1), 60_000)]),
            duty: BTreeMap::new(),
        };
        (
            supply,
            distribution,
            service,
            ProtectionWorld::new(&grid),
            request,
        )
    }

    #[test]
    fn blackout_recovery_and_atomic_rejection() {
        let (mut supply, distribution, service, mut protection, mut request) = fixture();
        request.electric_supply.insert(BusId(1), 0);
        let before = supply.tanks()[&NodeId(3)];
        let blackout = step(
            &mut supply,
            &distribution,
            &service,
            &mut protection,
            &request,
        )
        .unwrap();
        assert_eq!(blackout.delivered_wh, 0);
        assert_eq!(blackout.supply.released, 0);
        assert_eq!(supply.tanks()[&NodeId(3)], before);
        request.electric_supply.insert(BusId(1), 60_000);
        let restored = step(
            &mut supply,
            &distribution,
            &service,
            &mut protection,
            &request,
        )
        .unwrap();
        assert!(restored.supply.released > 0);
        let old_supply = supply.clone();
        let old_protection = protection.clone();
        request.isolated.insert(PipeId(3));
        assert_eq!(
            step(
                &mut supply,
                &distribution,
                &service,
                &mut protection,
                &request
            ),
            Err(Error::Isolation)
        );
        assert_eq!(supply, old_supply);
        assert_eq!(protection, old_protection);
    }

    #[test]
    fn matched_pump_evidence() {
        for watts in [0, 1000, 10_000, 60_000] {
            for liters_per_kwh in [1000, 5000, 10_000] {
                for hours in [1, 6] {
                    let (mut supply, distribution, service, mut protection, mut request) =
                        fixture();
                    let mut repeat_supply = supply.clone();
                    let mut repeat_protection = protection.clone();
                    request.hours = hours;
                    request.liters_per_kwh = liters_per_kwh;
                    request
                        .electric_supply
                        .insert(BusId(1), watts * u64::from(hours));
                    let report = step(
                        &mut supply,
                        &distribution,
                        &service,
                        &mut protection,
                        &request,
                    )
                    .unwrap();
                    let repeat = step(
                        &mut repeat_supply,
                        &distribution,
                        &service,
                        &mut repeat_protection,
                        &request,
                    )
                    .unwrap();
                    assert_eq!(report, repeat);
                    assert_eq!(supply, repeat_supply);
                    assert_eq!(protection, repeat_protection);
                    assert!(
                        report.water.balanced()
                            && report.electricity.flow.balanced()
                            && supply.balanced()
                    );
                    assert_eq!(report.delivered_wh, report.productive_wh + report.unused_wh);
                    assert_eq!(
                        report.supply.released,
                        report.water.sources_used[&request.pump]
                    );
                    if watts == 0 {
                        assert_eq!(report.supply.released, 0);
                    }
                    println!("WA04_ROW watts={watts} efficiency={liters_per_kwh} hours={hours} requested_wh={} delivered_wh={} released={} unused_wh={} balanced=true repeat_equal=true",
                        report.requested_wh, report.delivered_wh, report.supply.released, report.unused_wh);
                }
            }
        }
    }
}
