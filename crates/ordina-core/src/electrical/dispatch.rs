//! EL02: aggregate electrical energy dispatch. Network constraints follow in EL03.
use super::{ElectricalTopology, SourceKind, Storage};

const MAGIC: &[u8; 8] = b"ORDELD02";
const LIMIT: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchError {
    Topology,
    InvalidStorage,
    InvalidHours,
    Capacity,
    Overflow,
    Snapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request {
    pub hours: u8,
    pub demand_wh: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval {
    pub request: Request,
    pub generated_wh: u64,
    pub imported_wh: u64,
    pub discharged_wh: u64,
    pub served_wh: u64,
    pub unmet_wh: u64,
    pub charge_input_wh: u64,
    pub stored_added_wh: u64,
    pub charge_loss_wh: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispatch {
    topology: ElectricalTopology,
    generation_watts: u64,
    import_watts: u64,
    storage: Storage,
    initial_fuel_wh: u64,
    initial_stored_wh: u64,
    fuel_wh: u64,
    stored_wh: u64,
    elapsed_hours: u64,
    history: Vec<Interval>,
}

impl Dispatch {
    /// Fuel is measured in electrical-equivalent Wh. Storage losses occur on charge.
    pub fn new(
        topology: &ElectricalTopology,
        fuel_wh: u64,
        stored_wh: u64,
    ) -> Result<Self, DispatchError> {
        let inv = topology.inventory();
        let mut generators = inv
            .sources
            .iter()
            .filter(|s| s.kind == SourceKind::Generator);
        let generation_watts = generators.next().ok_or(DispatchError::Topology)?.max_watts;
        if generators.next().is_some() {
            return Err(DispatchError::Topology);
        }
        let mut imports = inv.sources.iter().filter(|s| s.kind == SourceKind::Import);
        let import_watts = imports.next().ok_or(DispatchError::Topology)?.max_watts;
        if imports.next().is_some() || inv.storage.len() != 1 {
            return Err(DispatchError::Topology);
        }
        let storage = inv.storage[0];
        if stored_wh > storage.capacity_wh {
            return Err(DispatchError::InvalidStorage);
        }
        Ok(Self {
            topology: topology.clone(),
            generation_watts,
            import_watts,
            storage,
            initial_fuel_wh: fuel_wh,
            initial_stored_wh: stored_wh,
            fuel_wh,
            stored_wh,
            elapsed_hours: 0,
            history: Vec::new(),
        })
    }

    pub fn fuel_wh(&self) -> u64 {
        self.fuel_wh
    }
    pub fn stored_wh(&self) -> u64 {
        self.stored_wh
    }
    pub fn elapsed_hours(&self) -> u64 {
        self.elapsed_hours
    }
    pub fn history(&self) -> &[Interval] {
        &self.history
    }

    pub fn step(&mut self, request: Request) -> Result<Interval, DispatchError> {
        if !(1..=24).contains(&request.hours) {
            return Err(DispatchError::InvalidHours);
        }
        if self.history.len() >= LIMIT {
            return Err(DispatchError::Capacity);
        }
        let hours = u64::from(request.hours);
        let limit = |watts: u64| watts.checked_mul(hours).ok_or(DispatchError::Overflow);
        let generation_limit = limit(self.generation_watts)?.min(self.fuel_wh);
        let import_limit = limit(self.import_watts)?;
        let discharge_limit = limit(self.storage.max_discharge_watts)?;
        let charge_limit = limit(self.storage.max_charge_watts)?;
        let generated_wh = generation_limit.min(request.demand_wh);
        let imported_wh = import_limit.min(request.demand_wh - generated_wh);
        let remaining = request.demand_wh - generated_wh - imported_wh;
        let discharged_wh = remaining.min(discharge_limit).min(self.stored_wh);
        let unmet_wh = remaining - discharged_wh;
        let served_wh = request.demand_wh - unmet_wh;
        // Charge only from unused local generation, never from imports.
        let room = self.storage.capacity_wh - (self.stored_wh - discharged_wh);
        let efficiency = u128::from(self.storage.efficiency_permille);
        let room_input = (u128::from(room) * 1000).div_ceil(efficiency);
        let room_input = u64::try_from(room_input).unwrap_or(u64::MAX);
        let mut charge_input_wh = (generation_limit - generated_wh)
            .min(charge_limit)
            .min(room_input);
        let mut stored_added_wh = (u128::from(charge_input_wh) * efficiency / 1000) as u64;
        if stored_added_wh == 0 {
            charge_input_wh = 0;
        }
        stored_added_wh = stored_added_wh.min(room);
        let charge_loss_wh = charge_input_wh - stored_added_wh;
        let generated_wh = generated_wh
            .checked_add(charge_input_wh)
            .ok_or(DispatchError::Overflow)?;
        let stored = (self.stored_wh - discharged_wh)
            .checked_add(stored_added_wh)
            .ok_or(DispatchError::Overflow)?;
        let elapsed = self
            .elapsed_hours
            .checked_add(hours)
            .ok_or(DispatchError::Overflow)?;
        let interval = Interval {
            request,
            generated_wh,
            imported_wh,
            discharged_wh,
            served_wh,
            unmet_wh,
            charge_input_wh,
            stored_added_wh,
            charge_loss_wh,
        };
        // Commit only after every calculation succeeds.
        self.fuel_wh -= generated_wh;
        self.stored_wh = stored;
        self.elapsed_hours = elapsed;
        self.history.push(interval);
        Ok(interval)
    }

    pub fn snapshot(&self) -> Vec<u8> {
        let topology = self.topology.canonical_bytes();
        let mut out = MAGIC.to_vec();
        out.extend((topology.len() as u64).to_le_bytes());
        out.extend(topology);
        out.extend(self.initial_fuel_wh.to_le_bytes());
        out.extend(self.initial_stored_wh.to_le_bytes());
        out.extend((self.history.len() as u64).to_le_bytes());
        for row in &self.history {
            out.push(row.request.hours);
            out.extend(row.request.demand_wh.to_le_bytes());
        }
        out
    }

    pub fn restore(topology: &ElectricalTopology, bytes: &[u8]) -> Result<Self, DispatchError> {
        let invalid = DispatchError::Snapshot;
        if !bytes.starts_with(MAGIC) {
            return Err(invalid);
        }
        let read = |offset: usize| -> Result<u64, DispatchError> {
            let end = offset.checked_add(8).ok_or(invalid)?;
            let slice = bytes.get(offset..end).ok_or(invalid)?;
            Ok(u64::from_le_bytes(slice.try_into().unwrap()))
        };
        let len = usize::try_from(read(8)?).map_err(|_| invalid)?;
        let end = 16usize.checked_add(len).ok_or(invalid)?;
        let canonical = topology.canonical_bytes();
        if bytes.get(16..end) != Some(canonical.as_slice()) {
            return Err(invalid);
        }
        let fuel = read(end)?;
        let stored = read(end.checked_add(8).ok_or(invalid)?)?;
        let count =
            usize::try_from(read(end.checked_add(16).ok_or(invalid)?)?).map_err(|_| invalid)?;
        if count > LIMIT {
            return Err(invalid);
        }
        let start = end.checked_add(24).ok_or(invalid)?;
        if bytes.len() != start.checked_add(count * 9).ok_or(invalid)? {
            return Err(invalid);
        }
        let mut state = Self::new(topology, fuel, stored).map_err(|_| invalid)?;
        for row in bytes[start..].as_chunks::<9>().0 {
            let request = Request {
                hours: row[0],
                demand_wh: u64::from_le_bytes(row[1..].try_into().unwrap()),
            };
            state.step(request).map_err(|_| invalid)?;
        }
        if state.snapshot() != bytes {
            return Err(invalid);
        }
        Ok(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::buildings::BuildingRegister;
    use crate::physical::zoning::LandRegister;
    use crate::physical::Topology;

    fn fixture() -> ElectricalTopology {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        ElectricalTopology::fixture(&sites, &buildings).unwrap()
    }

    fn balanced(row: Interval) {
        assert_eq!(
            u128::from(row.generated_wh)
                + u128::from(row.imported_wh)
                + u128::from(row.discharged_wh),
            u128::from(row.served_wh) + u128::from(row.charge_input_wh)
        );
        assert_eq!(row.request.demand_wh, row.served_wh + row.unmet_wh);
        assert_eq!(
            row.charge_input_wh,
            row.stored_added_wh + row.charge_loss_wh
        );
    }

    #[test]
    fn finite_fuel_storage_and_replay() {
        let grid = fixture();
        let mut d = Dispatch::new(&grid, 40_000, 0).unwrap();
        let first = d
            .step(Request {
                hours: 1,
                demand_wh: 20_000,
            })
            .unwrap();
        balanced(first);
        assert_eq!(
            (
                first.generated_wh,
                first.stored_added_wh,
                first.charge_loss_wh
            ),
            (30_000, 9000, 1000)
        );
        let second = d
            .step(Request {
                hours: 1,
                demand_wh: 100_000,
            })
            .unwrap();
        balanced(second);
        assert_eq!(
            (
                second.generated_wh,
                second.imported_wh,
                second.discharged_wh,
                second.unmet_wh
            ),
            (10_000, 50_000, 9000, 31_000)
        );
        assert_eq!((d.fuel_wh(), d.stored_wh()), (0, 0));
        let before = d.clone();
        assert_eq!(
            d.step(Request {
                hours: 0,
                demand_wh: 1
            }),
            Err(DispatchError::InvalidHours)
        );
        assert_eq!(d, before);
        let bytes = d.snapshot();
        assert_eq!(Dispatch::restore(&grid, &bytes).unwrap(), d);
        assert!(Dispatch::restore(&grid, &bytes[..bytes.len() - 1]).is_err());
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(Dispatch::restore(&grid, &trailing).is_err());
        assert_eq!(
            Dispatch::new(&grid, 0, 20_001),
            Err(DispatchError::InvalidStorage)
        );
    }

    #[test]
    fn matched_dispatch_evidence() {
        let grid = fixture();
        for fuel in [0, 40_000, 1_000_000] {
            for stored in [0, 20_000] {
                for hours in [1, 24] {
                    for shock in [false, true] {
                        let mut d = Dispatch::new(&grid, fuel, stored).unwrap();
                        for i in 0..4 {
                            let demand_wh = if shock && i >= 2 {
                                100_000 * u64::from(hours)
                            } else {
                                20_000 * u64::from(hours)
                            };
                            let before_fuel = d.fuel_wh();
                            let before_stored = d.stored_wh();
                            let row = d.step(Request { hours, demand_wh }).unwrap();
                            balanced(row);
                            assert_eq!(before_fuel - d.fuel_wh(), row.generated_wh);
                            assert_eq!(
                                before_stored - row.discharged_wh + row.stored_added_wh,
                                d.stored_wh()
                            );
                            if i == 1 {
                                d = Dispatch::restore(&grid, &d.snapshot()).unwrap();
                            }
                        }
                        assert_eq!(Dispatch::restore(&grid, &d.snapshot()).unwrap(), d);
                        let unmet: u64 = d.history().iter().map(|r| r.unmet_wh).sum();
                        println!("EL02_ROW fuel={fuel} stored={stored} hours={hours} shock={shock} fuel_left={} stored_left={} unmet_wh={unmet} replay_equal=true", d.fuel_wh(), d.stored_wh());
                    }
                }
            }
        }
    }
}
