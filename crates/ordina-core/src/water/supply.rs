//! WA02: finite raw water, treatment and potable storage at a distribution boundary.
use super::{Kind, Medium, NodeId, WaterTopology};
use std::collections::BTreeMap;

const MAGIC: &[u8; 8] = b"ORDWSU02";
const LIMIT: usize = 2048;

/// Raw quality classes are abstract simulation inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Clear,
    Turbid,
    Contaminated,
}

impl Quality {
    fn rank(self) -> u64 {
        match self {
            Self::Clear => 0,
            Self::Turbid => 1,
            Self::Contaminated => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceStock {
    pub liters: u64,
    pub quality: Quality,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreatmentPolicy {
    pub accepts: Quality,
    /// Fraction of raw input recovered as potable water, rounded down.
    pub recovery_permille: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Process {
    pub source: NodeId,
    pub treatment: NodeId,
    pub tank: NodeId,
    pub liters: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Release {
    pub tank: NodeId,
    /// Handoff to a potable pump or junction. Distribution is a later phase.
    pub outlet: NodeId,
    pub liters: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request {
    pub hours: u8,
    pub process: Option<Process>,
    pub release: Option<Release>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub request: Request,
    pub extracted: u64,
    pub potable: u64,
    pub loss: u64,
    pub released: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Config,
    Hours,
    Node,
    Path,
    Quality,
    Capacity,
    Stock,
    Overflow,
    JournalFull,
    Snapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supply {
    topology: WaterTopology,
    initial_sources: BTreeMap<NodeId, SourceStock>,
    policies: BTreeMap<NodeId, TreatmentPolicy>,
    initial_tanks: BTreeMap<NodeId, u64>,
    sources: BTreeMap<NodeId, SourceStock>,
    tanks: BTreeMap<NodeId, u64>,
    history: Vec<Receipt>,
}

impl Supply {
    pub fn new(
        topology: &WaterTopology,
        sources: BTreeMap<NodeId, SourceStock>,
        policies: BTreeMap<NodeId, TreatmentPolicy>,
        tanks: BTreeMap<NodeId, u64>,
    ) -> Result<Self, Error> {
        let nodes = &topology.inventory().nodes;
        let source_ids: Vec<_> = nodes
            .iter()
            .filter(|n| matches!(n.kind, Kind::Source { .. }))
            .map(|n| n.id)
            .collect();
        let treatment_ids: Vec<_> = nodes
            .iter()
            .filter(|n| matches!(n.kind, Kind::Treatment { .. }))
            .map(|n| n.id)
            .collect();
        let tank_caps: BTreeMap<_, _> = nodes
            .iter()
            .filter_map(|n| match n.kind {
                Kind::Tank { capacity_liters } => Some((n.id, capacity_liters)),
                _ => None,
            })
            .collect();
        if source_ids.iter().copied().ne(sources.keys().copied())
            || treatment_ids.iter().copied().ne(policies.keys().copied())
            || tank_caps.keys().ne(tanks.keys())
            || policies
                .values()
                .any(|p| !(1..=1000).contains(&p.recovery_permille))
            || tanks.iter().any(|(id, liters)| *liters > tank_caps[id])
        {
            return Err(Error::Config);
        }
        Ok(Self {
            topology: topology.clone(),
            initial_sources: sources.clone(),
            policies,
            initial_tanks: tanks.clone(),
            sources,
            tanks,
            history: Vec::new(),
        })
    }

    pub(super) fn topology(&self) -> &WaterTopology {
        &self.topology
    }

    pub fn sources(&self) -> &BTreeMap<NodeId, SourceStock> {
        &self.sources
    }
    pub fn tanks(&self) -> &BTreeMap<NodeId, u64> {
        &self.tanks
    }
    pub fn history(&self) -> &[Receipt] {
        &self.history
    }

    fn node(&self, id: NodeId) -> Result<Kind, Error> {
        self.topology
            .inventory()
            .nodes
            .iter()
            .find(|n| n.id == id)
            .map(|n| n.kind)
            .ok_or(Error::Node)
    }

    fn path(&self, from: NodeId, to: NodeId) -> Result<(), Error> {
        match self.topology.reachable(from, to, &Default::default()) {
            Some(true) => Ok(()),
            _ => Err(Error::Path),
        }
    }

    /// One process and one release per interval, in that order. No pipe capacity
    /// or pump energy is consumed here. Those constraints belong to WA03/WA04.
    pub fn step(&mut self, request: Request) -> Result<Receipt, Error> {
        if self.history.len() >= LIMIT {
            return Err(Error::JournalFull);
        }
        if !(1..=24).contains(&request.hours) {
            return Err(Error::Hours);
        }
        let hours = u64::from(request.hours);
        let mut sources = self.sources.clone();
        let mut tanks = self.tanks.clone();
        let mut receipt = Receipt {
            request,
            extracted: 0,
            potable: 0,
            loss: 0,
            released: 0,
        };
        if let Some(p) = request.process {
            let Kind::Source {
                liters_per_hour: yield_rate,
            } = self.node(p.source)?
            else {
                return Err(Error::Node);
            };
            let Kind::Treatment {
                liters_per_hour: rate,
            } = self.node(p.treatment)?
            else {
                return Err(Error::Node);
            };
            let Kind::Tank { capacity_liters } = self.node(p.tank)? else {
                return Err(Error::Node);
            };
            self.path(p.source, p.treatment)?;
            self.path(p.treatment, p.tank)?;
            let policy = self.policies[&p.treatment];
            let source = sources.get_mut(&p.source).ok_or(Error::Node)?;
            if source.quality.rank() > policy.accepts.rank() {
                return Err(Error::Quality);
            }
            if p.liters == 0
                || u128::from(p.liters) > u128::from(yield_rate.min(rate)) * u128::from(hours)
            {
                return Err(Error::Capacity);
            }
            source.liters = source.liters.checked_sub(p.liters).ok_or(Error::Stock)?;
            let potable =
                (u128::from(p.liters) * u128::from(policy.recovery_permille) / 1000) as u64;
            let tank = tanks.get_mut(&p.tank).ok_or(Error::Node)?;
            *tank = tank.checked_add(potable).ok_or(Error::Overflow)?;
            if *tank > capacity_liters {
                return Err(Error::Capacity);
            }
            receipt.extracted = p.liters;
            receipt.potable = potable;
            receipt.loss = p.liters - potable;
        }
        if let Some(r) = request.release {
            let Kind::Tank { .. } = self.node(r.tank)? else {
                return Err(Error::Node);
            };
            if !matches!(self.node(r.outlet)?, Kind::Pump { .. } | Kind::Junction)
                || !self
                    .topology
                    .inventory()
                    .nodes
                    .iter()
                    .any(|n| n.id == r.outlet && n.medium == Medium::Potable)
            {
                return Err(Error::Node);
            }
            self.path(r.tank, r.outlet)?;
            if r.liters == 0 {
                return Err(Error::Capacity);
            }
            let tank = tanks.get_mut(&r.tank).ok_or(Error::Node)?;
            *tank = tank.checked_sub(r.liters).ok_or(Error::Stock)?;
            receipt.released = r.liters;
        }
        self.sources = sources;
        self.tanks = tanks;
        self.history.push(receipt);
        debug_assert!(self.balanced());
        Ok(receipt)
    }

    pub fn balanced(&self) -> bool {
        let initial: u128 = self
            .initial_sources
            .values()
            .map(|s| u128::from(s.liters))
            .sum::<u128>()
            + self
                .initial_tanks
                .values()
                .map(|&v| u128::from(v))
                .sum::<u128>();
        let remaining: u128 = self
            .sources
            .values()
            .map(|s| u128::from(s.liters))
            .sum::<u128>()
            + self.tanks.values().map(|&v| u128::from(v)).sum::<u128>();
        let exits: u128 = self
            .history
            .iter()
            .map(|r| u128::from(r.loss) + u128::from(r.released))
            .sum();
        initial == remaining + exits
    }

    fn header(&self) -> Vec<u8> {
        let topology = self.topology.canonical_bytes();
        let mut bytes = MAGIC.to_vec();
        bytes.extend((topology.len() as u64).to_le_bytes());
        bytes.extend(topology);
        for (id, source) in &self.initial_sources {
            bytes.extend(id.0.to_le_bytes());
            bytes.extend(source.liters.to_le_bytes());
            bytes.extend(source.quality.rank().to_le_bytes());
        }
        for (id, policy) in &self.policies {
            bytes.extend(id.0.to_le_bytes());
            bytes.extend(policy.accepts.rank().to_le_bytes());
            bytes.extend(u64::from(policy.recovery_permille).to_le_bytes());
        }
        for (id, liters) in &self.initial_tanks {
            bytes.extend(id.0.to_le_bytes());
            bytes.extend(liters.to_le_bytes());
        }
        bytes
    }

    /// Replay against the same explicit topology and opening inventory.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut bytes = self.header();
        for receipt in &self.history {
            let r = receipt.request;
            let p = r.process;
            let v = r.release;
            let words = [
                u64::from(r.hours),
                u64::from(p.is_some()),
                p.map_or(0, |p| p.source.0),
                p.map_or(0, |p| p.treatment.0),
                p.map_or(0, |p| p.tank.0),
                p.map_or(0, |p| p.liters),
                u64::from(v.is_some()),
                v.map_or(0, |v| v.tank.0),
                v.map_or(0, |v| v.outlet.0),
                v.map_or(0, |v| v.liters),
            ];
            for w in words {
                bytes.extend(w.to_le_bytes());
            }
        }
        bytes
    }

    pub fn restore(mut genesis: Self, bytes: &[u8]) -> Result<Self, Error> {
        if !genesis.history.is_empty() {
            return Err(Error::Snapshot);
        }
        let header = genesis.header();
        let body = bytes
            .strip_prefix(header.as_slice())
            .ok_or(Error::Snapshot)?;
        if body.len() / 80 > LIMIT {
            return Err(Error::Snapshot);
        }
        let (records, remainder) = body.as_chunks::<80>();
        if !remainder.is_empty() {
            return Err(Error::Snapshot);
        }
        for record in records {
            let (chunks, _) = record.as_chunks::<8>();
            let w: Vec<_> = chunks.iter().map(|c| u64::from_le_bytes(*c)).collect();
            let process = match w[1] {
                0 => None,
                1 => Some(Process {
                    source: NodeId(w[2]),
                    treatment: NodeId(w[3]),
                    tank: NodeId(w[4]),
                    liters: w[5],
                }),
                _ => return Err(Error::Snapshot),
            };
            let release = match w[6] {
                0 => None,
                1 => Some(Release {
                    tank: NodeId(w[7]),
                    outlet: NodeId(w[8]),
                    liters: w[9],
                }),
                _ => return Err(Error::Snapshot),
            };
            genesis
                .step(Request {
                    hours: u8::try_from(w[0]).map_err(|_| Error::Snapshot)?,
                    process,
                    release,
                })
                .map_err(|_| Error::Snapshot)?;
        }
        if genesis.snapshot() != bytes {
            return Err(Error::Snapshot);
        }
        Ok(genesis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physical::buildings::BuildingRegister;
    use crate::physical::zoning::LandRegister;
    use crate::physical::Topology;

    fn fixture(quality: Quality, recovery: u16, stock: u64) -> Supply {
        let sites = Topology::fixture();
        let buildings = BuildingRegister::fixture(&sites, &LandRegister::fixture());
        let topology = WaterTopology::fixture(&sites, &buildings).unwrap();
        Supply::new(
            &topology,
            BTreeMap::from([(
                NodeId(1),
                SourceStock {
                    liters: stock,
                    quality,
                },
            )]),
            BTreeMap::from([(
                NodeId(2),
                TreatmentPolicy {
                    accepts: Quality::Turbid,
                    recovery_permille: recovery,
                },
            )]),
            BTreeMap::from([(NodeId(3), 1000)]),
        )
        .unwrap()
    }

    fn process(liters: u64) -> Process {
        Process {
            source: NodeId(1),
            treatment: NodeId(2),
            tank: NodeId(3),
            liters,
        }
    }

    #[test]
    fn rejects_atomically_and_replays() {
        let genesis = fixture(Quality::Clear, 900, 10_000);
        let mut supply = genesis.clone();
        let request = Request {
            hours: 1,
            process: Some(process(1000)),
            release: Some(Release {
                tank: NodeId(3),
                outlet: NodeId(4),
                liters: 500,
            }),
        };
        supply.step(request).unwrap();
        let before = supply.clone();
        assert_eq!(
            supply.step(Request {
                process: Some(process(20_000)),
                ..request
            }),
            Err(Error::Stock)
        );
        assert_eq!(supply, before);
        assert_eq!(
            Supply::restore(genesis.clone(), &supply.snapshot()).unwrap(),
            supply
        );
        let mut broken = supply.snapshot();
        broken.push(0);
        assert_eq!(Supply::restore(genesis, &broken), Err(Error::Snapshot));
    }

    #[test]
    fn matched_supply_evidence() {
        for quality in [Quality::Clear, Quality::Turbid, Quality::Contaminated] {
            for recovery in [500, 750, 900, 1000] {
                for hours in [1, 24] {
                    let genesis = fixture(quality, recovery, 50_000);
                    let mut supply = genesis.clone();
                    let result = supply.step(Request {
                        hours,
                        process: Some(process(1000)),
                        release: Some(Release {
                            tank: NodeId(3),
                            outlet: NodeId(4),
                            liters: 500,
                        }),
                    });
                    if quality == Quality::Contaminated {
                        assert_eq!(result, Err(Error::Quality));
                        assert_eq!(supply, genesis);
                    } else {
                        let receipt = result.unwrap();
                        assert_eq!(receipt.extracted, receipt.potable + receipt.loss);
                        assert_eq!(receipt.potable, u64::from(recovery));
                    }
                    assert!(supply.balanced());
                    assert_eq!(
                        Supply::restore(genesis, &supply.snapshot()).unwrap(),
                        supply
                    );
                    println!("WA02_ROW quality={} recovery={recovery} hours={hours} accepted={} tank={} balanced=true replay_equal=true",
                        quality.rank(), result.is_ok(), supply.tanks()[&NodeId(3)]);
                }
            }
        }
    }
}
