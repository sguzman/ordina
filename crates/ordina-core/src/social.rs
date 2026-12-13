//! H01: deterministic resident identity and bounded initial social state.
//! No economic behavior changes and no clinical interpretation of scores.
use crate::circulation::HOUSEHOLDS;
use crate::economy::{AccountId, Reject};
use crate::regional::{Config, HouseholdStats, Input, RegionalEconomy};

const MAGIC: &[u8; 8] = b"ORDSOC01";
const PREFIX_LEN: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResidentId(pub u64);

/// Synthetic integer index, never a diagnostic or empirical measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score(u8);

impl Score {
    fn seeded(seed: u64, resident: ResidentId, field: u64) -> Self {
        let domain = resident
            .0
            .wrapping_mul(0x9e3779b97f4a7c15)
            .wrapping_add(field.wrapping_mul(0xd1b54a32d192ed03));
        Self((crate::mix(seed ^ domain) % 101) as u8)
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dispositions {
    pub sociability: Score,
    pub routine_preference: Score,
    pub risk_aversion: Score,
    pub stress_sensitivity: Score,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Psychology {
    pub stress: Score,
    pub perceived_security: Score,
    pub belonging: Score,
    pub energy: Score,
    pub optimism: Score,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resident {
    pub id: ResidentId,
    pub household: AccountId,
    pub dispositions: Dispositions,
    pub psychology: Psychology,
}

/// Administrative projection of a resident's own economic circumstances.
/// This is not a belief or a public/diegetic information source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResidentEconomy {
    pub day: u64,
    pub id: ResidentId,
    pub household: AccountId,
    pub employer: Option<AccountId>,
    pub household_stats: HouseholdStats,
    pub bill_arrears: [u64; 2],
}

fn residents(seed: u64) -> [Resident; 3] {
    std::array::from_fn(|i| {
        let id = ResidentId(i as u64 + 1);
        let score = |field| Score::seeded(seed, id, field);
        Resident {
            id,
            household: HOUSEHOLDS[i],
            dispositions: Dispositions {
                sociability: score(0),
                routine_preference: score(1),
                risk_aversion: score(2),
                stress_sensitivity: score(3),
            },
            psychology: Psychology {
                stress: score(4),
                perceived_security: score(5),
                belonging: score(6),
                energy: score(7),
                optimism: score(8),
            },
        }
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialWorld {
    seed: u64,
    economy: RegionalEconomy,
    residents: [Resident; 3],
}

impl SocialWorld {
    pub fn new(config: Config, seed: u64) -> Result<Self, Reject> {
        Ok(Self {
            seed,
            economy: RegionalEconomy::with_observability(config)?,
            residents: residents(seed),
        })
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn day(&self) -> u64 {
        self.economy.day()
    }

    /// Privileged inspection only. No mutable access to the economic kernel.
    pub fn economy(&self) -> &RegionalEconomy {
        &self.economy
    }

    pub fn residents(&self) -> &[Resident; 3] {
        &self.residents
    }

    pub fn resident_economy(&self, id: ResidentId) -> Option<ResidentEconomy> {
        let index = self.residents.iter().position(|r| r.id == id)?;
        let resident = self.residents[index];
        Some(ResidentEconomy {
            day: self.day(),
            id,
            household: resident.household,
            employer: self.economy.jobs()[index],
            household_stats: self.economy.household_stats()[index],
            bill_arrears: self.economy.bills()[index],
        })
    }

    pub fn apply(&mut self, input: Input) -> Result<(), Reject> {
        self.economy.apply(input)
    }

    /// H01 state is immutable and reproduced from the persisted seed.
    pub fn snapshot(&self) -> Vec<u8> {
        let inner = self.economy.snapshot();
        let mut bytes = Vec::with_capacity(PREFIX_LEN + inner.len());
        bytes.extend(MAGIC);
        bytes.extend(self.seed.to_le_bytes());
        bytes.extend(inner);
        bytes
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        if bytes.len() < PREFIX_LEN || &bytes[..8] != MAGIC {
            return Err(Reject::InvalidSnapshot);
        }
        let seed = u64::from_le_bytes(bytes[8..PREFIX_LEN].try_into().unwrap());
        let economy = RegionalEconomy::restore(&bytes[PREFIX_LEN..])?;
        if !economy.observability_enabled() || economy.snapshot() != bytes[PREFIX_LEN..] {
            return Err(Reject::InvalidSnapshot);
        }
        Ok(Self {
            seed,
            economy,
            residents: residents(seed),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_mapping_and_bounded_dispositions() {
        for seed in [0, 1, 42, u64::MAX] {
            let world = SocialWorld::new(Config::default(), seed).unwrap();
            assert_eq!(world, SocialWorld::new(Config::default(), seed).unwrap());
            for (i, resident) in world.residents().iter().enumerate() {
                assert_eq!(resident.id, ResidentId(i as u64 + 1));
                assert_eq!(resident.household, HOUSEHOLDS[i]);
                let view = world.resident_economy(resident.id).unwrap();
                assert_eq!(view.household, resident.household);
                assert_eq!(view.employer, None);
                let d = resident.dispositions;
                let p = resident.psychology;
                for value in [
                    d.sociability,
                    d.routine_preference,
                    d.risk_aversion,
                    d.stress_sensitivity,
                    p.stress,
                    p.perceived_security,
                    p.belonging,
                    p.energy,
                    p.optimism,
                ] {
                    assert!(value.get() <= 100);
                }
            }
            assert_ne!(
                world.residents()[0].dispositions,
                world.residents()[1].dispositions
            );
            assert!(world.resident_economy(ResidentId(0)).is_none());
        }
        assert_ne!(residents(0), residents(1));
    }

    #[test]
    fn rejects_invalid_envelopes_and_preserves_rejected_inputs() {
        let mut world = SocialWorld::new(Config::default(), 42).unwrap();
        let snapshot = world.snapshot();
        assert!(world.apply(Input::SupplyCapacity(13)).is_err());
        assert_eq!(world.snapshot(), snapshot);
        assert!(world.apply(Input::Advance(366)).is_err());
        assert_eq!(world.snapshot(), snapshot);
        let mut wrong_magic = snapshot.clone();
        wrong_magic[0] ^= 1;
        assert_eq!(
            SocialWorld::restore(&wrong_magic),
            Err(Reject::InvalidSnapshot)
        );
        assert!(SocialWorld::restore(&snapshot[..15]).is_err());
        let mut trailing = snapshot.clone();
        trailing.push(0);
        assert!(SocialWorld::restore(&trailing).is_err());
        let mut legacy = snapshot[..PREFIX_LEN].to_vec();
        legacy.extend(RegionalEconomy::new(Config::default()).unwrap().snapshot());
        assert_eq!(SocialWorld::restore(&legacy), Err(Reject::InvalidSnapshot));
    }

    #[test]
    fn matched_identity_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    let config = Config {
                        regional_cash: reserve,
                        ..Config::default()
                    };
                    let mut world = SocialWorld::new(config, seed).unwrap();
                    let initial_residents = *world.residents();
                    let mut baseline = RegionalEconomy::with_observability(config).unwrap();
                    for day in 1..=days {
                        if day == 31 || day == 61 {
                            let capacity = if day == 31 { 3 } else { 12 };
                            world.apply(Input::SupplyCapacity(capacity)).unwrap();
                            baseline.apply(Input::SupplyCapacity(capacity)).unwrap();
                        }
                        world.apply(Input::Advance(1)).unwrap();
                        baseline.apply(Input::Advance(1)).unwrap();
                        assert_eq!(world.economy(), &baseline);
                        assert_eq!(world.residents(), &initial_residents);
                        for resident in world.residents() {
                            let view = world.resident_economy(resident.id).unwrap();
                            assert_eq!(view.day, day);
                            let i = (resident.id.0 - 1) as usize;
                            assert_eq!(view.household_stats, baseline.household_stats()[i]);
                            assert_eq!(view.employer, baseline.jobs()[i]);
                            assert_eq!(view.bill_arrears, baseline.bills()[i]);
                        }
                        if day == days / 2 {
                            let restored = SocialWorld::restore(&world.snapshot()).unwrap();
                            assert_eq!(world, restored);
                            world = restored;
                        }
                    }
                    assert!(world.economy().balanced());
                    assert_eq!(SocialWorld::restore(&world.snapshot()).unwrap(), world);
                    let stats = world.economy().household_stats();
                    println!(
                        "H01_ROW seed={seed} reserve={reserve} days={days} residents={:?} food={:?} unmet={:?} jobless={} economic_equal=true replay_equal=true",
                        world.residents(),
                        stats.map(|s| s.food_servings),
                        stats.map(|s| s.unmet_food),
                        world.economy().stats().jobless_days
                    );
                }
            }
        }
    }
}
