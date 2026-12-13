//! H01: deterministic resident identity and bounded initial social state.
//! No economic behavior changes and no clinical interpretation of scores.
use crate::circulation::{HOUSEHOLDS, MAX_DAYS};
use crate::economy::{AccountId, Reject};
use crate::regional::{Config, HouseholdStats, Input, RegionalEconomy};

use std::collections::VecDeque;

pub mod beliefs;
pub mod relationships;
pub mod support;

#[cfg(test)]
mod review;
use beliefs::BeliefLayer;
use relationships::SocialNetwork;
use support::SupportLayer;

const MAGIC: &[u8; 8] = b"ORDSOC01";
const EXPERIENCE_MAGIC: &[u8; 8] = b"ORDSOC02";
const ROUTINE_MAGIC: &[u8; 8] = b"ORDSOC03";
const RELATIONSHIP_MAGIC: &[u8; 8] = b"ORDSOC04";
const BELIEF_MAGIC: &[u8; 8] = b"ORDSOC05";
const SUPPORT_MAGIC: &[u8; 8] = b"ORDSOC06";
pub const MEMORY_DAYS: usize = 30;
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

    fn bounded(value: i32) -> Self {
        Self(value.clamp(0, 100) as u8)
    }

    fn toward(self, target: i32) -> Self {
        let delta = target.clamp(0, 100) - i32::from(self.0);
        Self::bounded(i32::from(self.0) + delta.signum() * (delta.abs() / 8).max(1))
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

/// Private observation of one completed economic day. Income is cash received,
/// not promised wages. Employment is the recorded assignment, not a claim
/// that a shift was completed. Arrears are checkpoint balances, not diagnoses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyExperience {
    pub day: u64,
    pub resident: ResidentId,
    pub food_servings: u64,
    pub missed_food: u64,
    pub income_received: u128,
    pub employer: Option<AccountId>,
    pub arrears_before: [u64; 2],
    pub arrears_after: [u64; 2],
    pub first_event: u64,
    pub last_event: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryRecord {
    pub experience: DailyExperience,
    pub before: Psychology,
    pub after: Psychology,
    pub hardship_before: Score,
    pub hardship_after: Score,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExperienceHistory {
    hardship: u8,
    total_days: u64,
    hardship_days: u64,
    recent: VecDeque<MemoryRecord>,
}

impl ExperienceHistory {
    pub fn hardship(&self) -> u8 {
        self.hardship
    }

    pub fn total_days(&self) -> u64 {
        self.total_days
    }

    pub fn hardship_days(&self) -> u64 {
        self.hardship_days
    }

    pub fn recent(&self) -> &VecDeque<MemoryRecord> {
        &self.recent
    }

    fn observe(&mut self, resident: &mut Resident, experience: DailyExperience) {
        let before = resident.psychology;
        let hardship_before = Score(self.hardship);
        let rising_arrears = experience
            .arrears_before
            .into_iter()
            .zip(experience.arrears_after)
            .any(|(a, b)| b > a);
        let burden = 12 * experience.missed_food.min(2) as i32
            + 8 * i32::from(experience.employer.is_none())
            + 4 * i32::from(experience.income_received == 0)
            + 4 * i32::from(rising_arrears);
        let accumulated = i32::from(self.hardship);
        self.hardship = (accumulated - ((accumulated + 7) / 8) + burden).clamp(0, 100) as u8;
        let h = i32::from(self.hardship);
        let sensitivity = i32::from(resident.dispositions.stress_sensitivity.get());
        let stress_target = 15 + h * (50 + sensitivity) / 100;
        let security_target = 85 - h * 3 / 4;
        let energy_target = 80 - h / 2 - 10 * experience.missed_food.min(2) as i32;
        let optimism_target = 80 - h * 3 / 5;
        resident.psychology = Psychology {
            stress: before.stress.toward(stress_target),
            perceived_security: before.perceived_security.toward(security_target),
            belonging: before.belonging,
            energy: before.energy.toward(energy_target),
            optimism: before.optimism.toward(optimism_target),
        };
        self.total_days += 1;
        self.hardship_days += u64::from(burden > 0);
        if self.recent.len() == MEMORY_DAYS {
            self.recent.pop_front();
        }
        self.recent.push_back(MemoryRecord {
            experience,
            before,
            after: resident.psychology,
            hardship_before,
            hardship_after: Score(self.hardship),
        });
    }
}

/// Hours reserved or chosen in one day. Social availability is not an encounter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DailyHours {
    pub work: u8,
    pub personal: u8,
    pub rest: u8,
    pub solitude: u8,
    pub leisure: u8,
    pub social: u8,
}

impl DailyHours {
    pub fn total(self) -> u16 {
        u16::from(self.work)
            + u16::from(self.personal)
            + u16::from(self.rest)
            + u16::from(self.solitude)
            + u16::from(self.leisure)
            + u16::from(self.social)
    }

    fn discretionary(self) -> [u8; 4] {
        [
            self.rest.saturating_sub(8),
            self.solitude,
            self.leisure,
            self.social,
        ]
    }
}

/// Inspector-only decision trace. Index order is extra rest, solitude,
/// leisure, social availability; equal marginal priorities use this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutineRecord {
    pub day: u64,
    pub resident: ResidentId,
    pub employer: Option<AccountId>,
    pub psychology: Psychology,
    pub hardship: u8,
    pub dispositions: Dispositions,
    pub previous: Option<DailyHours>,
    pub free_hours: u8,
    pub base_priorities: [i32; 4],
    pub hours: DailyHours,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoutineHistory {
    total_days: u64,
    totals: [u64; 6],
    changes: u64,
    recent: VecDeque<RoutineRecord>,
}

impl RoutineHistory {
    pub fn total_days(&self) -> u64 {
        self.total_days
    }

    /// Work, personal routines, rest, solitude, leisure, social availability.
    pub fn totals(&self) -> [u64; 6] {
        self.totals
    }

    pub fn changes(&self) -> u64 {
        self.changes
    }

    pub fn recent(&self) -> &VecDeque<RoutineRecord> {
        &self.recent
    }

    fn plan(&mut self, resident: &Resident, hardship: u8, day: u64, employer: Option<AccountId>) {
        let p = resident.psychology;
        let d = resident.dispositions;
        let stress = i32::from(p.stress.get());
        let energy = i32::from(p.energy.get());
        let sociability = i32::from(d.sociability.get());
        let h = i32::from(hardship);
        let preference = i32::from(d.routine_preference.get());
        let previous = self.recent.back().map(|r| r.hours);
        let prior = previous.unwrap_or_default().discretionary();
        let base_priorities = [
            30 + (100 - energy) / 2 + h / 3,
            20 + (100 - sociability) / 2 + stress / 3,
            25 + energy / 3 + i32::from(p.optimism.get()) / 3 - h / 3,
            15 + sociability * 2 / 3 + i32::from(p.belonging.get()) / 5 - stress / 2,
        ];
        let work = if employer.is_some() { 8 } else { 0 };
        let free_hours = 24 - work - 2 - 8;
        let mut chosen = [0u8; 4];
        for _ in 0..free_hours {
            let mut best = 0;
            let mut best_priority = i32::MIN;
            for i in 0..4 {
                let priority = base_priorities[i] - 16 * i32::from(chosen[i])
                    + if chosen[i] < prior[i] {
                        preference / 4
                    } else {
                        0
                    };
                if priority > best_priority {
                    best = i;
                    best_priority = priority;
                }
            }
            chosen[best] += 1;
        }
        let hours = DailyHours {
            work,
            personal: 2,
            rest: 8 + chosen[0],
            solitude: chosen[1],
            leisure: chosen[2],
            social: chosen[3],
        };
        self.total_days += 1;
        self.changes += u64::from(previous.is_some_and(|prior| prior != hours));
        for (total, hours) in self.totals.iter_mut().zip([
            hours.work,
            hours.personal,
            hours.rest,
            hours.solitude,
            hours.leisure,
            hours.social,
        ]) {
            *total += u64::from(hours);
        }
        if self.recent.len() == MEMORY_DAYS {
            self.recent.pop_front();
        }
        self.recent.push_back(RoutineRecord {
            day,
            resident: resident.id,
            employer,
            psychology: p,
            hardship,
            dispositions: d,
            previous,
            free_hours,
            base_priorities,
            hours,
        });
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialWorld {
    seed: u64,
    economy: RegionalEconomy,
    residents: [Resident; 3],
    experiences_enabled: bool,
    histories: [ExperienceHistory; 3],
    routines_enabled: bool,
    routines: [RoutineHistory; 3],
    relationships_enabled: bool,
    network: SocialNetwork,
    beliefs_enabled: bool,
    beliefs: BeliefLayer,
    support_enabled: bool,
    support: SupportLayer,
}

impl SocialWorld {
    pub fn new(config: Config, seed: u64) -> Result<Self, Reject> {
        Self::with_policy(config, seed, 1)
    }

    pub fn with_experiences(config: Config, seed: u64) -> Result<Self, Reject> {
        Self::with_policy(config, seed, 2)
    }

    pub fn with_routines(config: Config, seed: u64) -> Result<Self, Reject> {
        Self::with_policy(config, seed, 3)
    }

    pub fn with_relationships(config: Config, seed: u64) -> Result<Self, Reject> {
        Self::with_policy(config, seed, 4)
    }

    pub fn with_beliefs(config: Config, seed: u64) -> Result<Self, Reject> {
        Self::with_policy(config, seed, 5)
    }

    pub fn with_support(config: Config, seed: u64) -> Result<Self, Reject> {
        Self::with_policy(config, seed, 6)
    }

    fn with_policy(config: Config, seed: u64, version: u8) -> Result<Self, Reject> {
        Ok(Self {
            seed,
            economy: RegionalEconomy::with_observability(config)?,
            residents: residents(seed),
            experiences_enabled: version >= 2,
            histories: std::array::from_fn(|_| ExperienceHistory::default()),
            routines_enabled: version >= 3,
            routines: std::array::from_fn(|_| RoutineHistory::default()),
            relationships_enabled: version >= 4,
            network: SocialNetwork::default(),
            beliefs_enabled: version >= 5,
            beliefs: BeliefLayer::default(),
            support_enabled: version >= 6,
            support: SupportLayer::default(),
        })
    }

    /// Private inspector; does not expose hidden state to simulated residents.
    pub fn network(&self) -> Option<&SocialNetwork> {
        self.relationships_enabled.then_some(&self.network)
    }

    /// Private belief inspector, not an agent-facing global truth source.
    pub fn beliefs(&self) -> Option<&BeliefLayer> {
        self.beliefs_enabled.then_some(&self.beliefs)
    }

    /// Administrative support ledger, separate from all earlier policies.
    pub fn support(&self) -> Option<&SupportLayer> {
        self.support_enabled.then_some(&self.support)
    }

    pub fn effective_psychology(&self, id: ResidentId) -> Option<Psychology> {
        let resident = self.residents.iter().find(|r| r.id == id)?;
        Some(self.support.adjustment(id)?.effective(resident.psychology))
    }

    pub fn routines_enabled(&self) -> bool {
        self.routines_enabled
    }

    /// Administrative inspection; availability does not imply social contact.
    pub fn routine(&self, id: ResidentId) -> Option<&RoutineHistory> {
        let index = self.residents.iter().position(|r| r.id == id)?;
        self.routines_enabled.then_some(&self.routines[index])
    }

    pub fn experiences_enabled(&self) -> bool {
        self.experiences_enabled
    }

    /// Private inspector, not an agent knowledge interface.
    pub fn history(&self, id: ResidentId) -> Option<&ExperienceHistory> {
        let index = self
            .residents
            .iter()
            .position(|resident| resident.id == id)?;
        self.experiences_enabled.then_some(&self.histories[index])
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
        if !self.experiences_enabled {
            return self.economy.apply(input);
        }
        if let Input::Advance(days) = input {
            if self
                .day()
                .checked_add(days)
                .is_none_or(|end| end > MAX_DAYS)
            {
                return Err(Reject::Overflow);
            }
            for _ in 0..days {
                self.experience_day()?;
            }
            Ok(())
        } else {
            self.economy.apply(input)
        }
    }

    fn experience_day(&mut self) -> Result<(), Reject> {
        let before = self.economy.household_stats();
        let arrears_before = self.economy.bills();
        let event_start = self.economy.events().len();
        self.economy.apply(Input::Advance(1))?;
        let after = self.economy.household_stats();
        let arrears_after = self.economy.bills();
        let jobs = self.economy.jobs();
        let day = self.day();
        let events = self.economy.events();
        let first_event = events[event_start].id;
        let last_event = events.last().expect("completed day has events").id;
        for (i, (resident, history)) in self
            .residents
            .iter_mut()
            .zip(self.histories.iter_mut())
            .enumerate()
        {
            let experience = DailyExperience {
                day,
                resident: resident.id,
                food_servings: after[i].food_servings - before[i].food_servings,
                missed_food: after[i].unmet_food - before[i].unmet_food,
                income_received: after[i].income - before[i].income,
                employer: jobs[i],
                arrears_before: arrears_before[i],
                arrears_after: arrears_after[i],
                first_event,
                last_event,
            };
            history.observe(resident, experience);
            if self.routines_enabled {
                self.routines[i].plan(resident, history.hardship(), day, jobs[i]);
            }
        }
        if self.relationships_enabled {
            let available = self
                .routines
                .each_ref()
                .map(|r| r.recent().back().unwrap().hours.social);
            self.network
                .advance(self.seed, day, &self.residents, available);
        }
        if self.beliefs_enabled {
            let observations = self
                .histories
                .each_ref()
                .map(|h| h.recent().back().unwrap().experience);
            self.beliefs.advance(
                self.seed,
                &self.residents,
                observations,
                self.network.recent().back().unwrap(),
            );
        }
        if self.support_enabled {
            let hardship = self.histories.each_ref().map(|h| h.hardship());
            self.support
                .advance(self.seed, &self.residents, hardship, &self.network);
        }
        Ok(())
    }

    /// All policies reconstruct social state from the seed and canonical
    /// economic input stream; H01 retains its original bytes and semantics.
    pub fn snapshot(&self) -> Vec<u8> {
        let inner = self.economy.snapshot();
        let mut bytes = Vec::with_capacity(PREFIX_LEN + inner.len());
        bytes.extend(if self.support_enabled {
            SUPPORT_MAGIC
        } else if self.beliefs_enabled {
            BELIEF_MAGIC
        } else if self.relationships_enabled {
            RELATIONSHIP_MAGIC
        } else if self.routines_enabled {
            ROUTINE_MAGIC
        } else if self.experiences_enabled {
            EXPERIENCE_MAGIC
        } else {
            MAGIC
        });
        bytes.extend(self.seed.to_le_bytes());
        bytes.extend(inner);
        bytes
    }

    pub fn restore(bytes: &[u8]) -> Result<Self, Reject> {
        if bytes.len() < PREFIX_LEN {
            return Err(Reject::InvalidSnapshot);
        }
        let version = match &bytes[..8] {
            magic if magic == MAGIC => 1,
            magic if magic == EXPERIENCE_MAGIC => 2,
            magic if magic == ROUTINE_MAGIC => 3,
            magic if magic == RELATIONSHIP_MAGIC => 4,
            magic if magic == BELIEF_MAGIC => 5,
            magic if magic == SUPPORT_MAGIC => 6,
            _ => return Err(Reject::InvalidSnapshot),
        };
        let seed = u64::from_le_bytes(bytes[8..PREFIX_LEN].try_into().unwrap());
        let economy = RegionalEconomy::restore(&bytes[PREFIX_LEN..])?;
        if !economy.observability_enabled() || economy.snapshot() != bytes[PREFIX_LEN..] {
            return Err(Reject::InvalidSnapshot);
        }
        if version >= 2 {
            let mut world = Self::with_policy(economy.config(), seed, version)?;
            for &input in economy.inputs() {
                world.apply(input).map_err(|_| Reject::InvalidSnapshot)?;
            }
            if world.economy != economy {
                return Err(Reject::InvalidSnapshot);
            }
            Ok(world)
        } else {
            Ok(Self {
                seed,
                economy,
                residents: residents(seed),
                experiences_enabled: false,
                histories: std::array::from_fn(|_| ExperienceHistory::default()),
                routines_enabled: false,
                routines: std::array::from_fn(|_| RoutineHistory::default()),
                relationships_enabled: false,
                network: SocialNetwork::default(),
                beliefs_enabled: false,
                beliefs: BeliefLayer::default(),
                support_enabled: false,
                support: SupportLayer::default(),
            })
        }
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

#[cfg(test)]
mod experience_tests {
    use super::*;

    fn experience(day: u64, hard: bool) -> DailyExperience {
        DailyExperience {
            day,
            resident: ResidentId(1),
            food_servings: if hard { 0 } else { 2 },
            missed_food: if hard { 2 } else { 0 },
            income_received: if hard { 0 } else { 16 },
            employer: if hard {
                None
            } else {
                Some(crate::circulation::PRODUCER)
            },
            arrears_before: [0, 0],
            arrears_after: [0, 0],
            first_event: day,
            last_event: day,
        }
    }

    #[test]
    fn identical_experience_different_sensitivity_and_gradual_recovery() {
        let mut low = residents(42)[0];
        low.dispositions.stress_sensitivity = Score(0);
        let mut high = low;
        high.dispositions.stress_sensitivity = Score(100);
        let mut low_history = ExperienceHistory::default();
        let mut high_history = ExperienceHistory::default();
        for day in 1..=30 {
            low_history.observe(&mut low, experience(day, true));
            high_history.observe(&mut high, experience(day, true));
        }
        assert!(high.psychology.stress.get() > low.psychology.stress.get());
        let stressed = high.psychology;
        let burden = high_history.hardship();
        high_history.observe(&mut high, experience(31, false));
        assert!(high_history.hardship() < burden);
        assert!(high.psychology.stress.get() > 50);
        for day in 32..=90 {
            high_history.observe(&mut high, experience(day, false));
        }
        assert!(high.psychology.stress.get() < stressed.stress.get());
        assert!(high.psychology.perceived_security.get() > stressed.perceived_security.get());
        assert_eq!(high.psychology.belonging, stressed.belonging);
        assert_eq!(high_history.total_days(), 90);
        assert_eq!(high_history.hardship_days(), 30);
        assert_eq!(high_history.recent().len(), MEMORY_DAYS);
        assert_eq!(high_history.recent().front().unwrap().experience.day, 61);
    }

    #[test]
    fn chunked_advance_and_rejection_are_exact() {
        let config = Config::default();
        let mut chunked = SocialWorld::with_experiences(config, 42).unwrap();
        let mut daily = chunked.clone();
        chunked.apply(Input::Advance(60)).unwrap();
        for _ in 0..60 {
            daily.apply(Input::Advance(1)).unwrap();
        }
        assert_eq!(chunked, daily);
        assert_eq!(&chunked.snapshot()[..8], EXPERIENCE_MAGIC);
        let before = chunked.clone();
        assert_eq!(chunked.apply(Input::Advance(306)), Err(Reject::Overflow));
        assert!(chunked.apply(Input::SupplyCapacity(13)).is_err());
        assert_eq!(chunked, before);
        assert_eq!(SocialWorld::restore(&chunked.snapshot()).unwrap(), chunked);
        let legacy = SocialWorld::new(config, 42).unwrap();
        assert_eq!(&legacy.snapshot()[..8], MAGIC);
        assert!(legacy.history(ResidentId(1)).is_none());
        assert!(chunked.history(ResidentId(0)).is_none());
    }

    #[test]
    fn matched_experience_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = SocialWorld::with_experiences(config, seed).unwrap();
                        let initial = *world.residents();
                        let mut baseline = RegionalEconomy::with_observability(config).unwrap();
                        let mut stress_at_60 = [0; 3];
                        for day in 1..=days {
                            if shock && (day == 31 || day == 61) {
                                let capacity = if day == 31 { 3 } else { 12 };
                                world.apply(Input::SupplyCapacity(capacity)).unwrap();
                                baseline.apply(Input::SupplyCapacity(capacity)).unwrap();
                            }
                            world.apply(Input::Advance(1)).unwrap();
                            baseline.apply(Input::Advance(1)).unwrap();
                            assert_eq!(world.economy(), &baseline);
                            for (i, resident) in world.residents().iter().enumerate() {
                                let history = world.history(resident.id).unwrap();
                                let last = history.recent().back().unwrap();
                                assert_eq!(history.total_days(), day);
                                assert_eq!(history.recent().len(), (day as usize).min(MEMORY_DAYS));
                                assert_eq!(last.experience.day, day);
                                assert_eq!(last.experience.resident, resident.id);
                                assert_eq!(
                                    last.experience.food_servings + last.experience.missed_food,
                                    2
                                );
                                assert_eq!(last.after, resident.psychology);
                                assert_eq!(resident.dispositions, initial[i].dispositions);
                                assert_eq!(
                                    resident.psychology.belonging,
                                    initial[i].psychology.belonging
                                );
                                assert!(last.experience.first_event <= last.experience.last_event);
                            }
                            if day == 60 {
                                stress_at_60 = world.residents().map(|r| r.psychology.stress.get());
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
                            "H02_ROW seed={seed} reserve={reserve} days={days} shock={shock} stress_day60={stress_at_60:?} psychology={:?} hardship={:?} hardship_days={:?} memory={:?} experience_days={:?} food={:?} unmet={:?} economic_equal=true replay_equal=true",
                            world.residents().map(|r| r.psychology),
                            world.histories.each_ref().map(|h| h.hardship()),
                            world.histories.each_ref().map(|h| h.hardship_days()),
                            world.histories.each_ref().map(|h| h.recent().len()),
                            world.histories.each_ref().map(|h| h.total_days()),
                            stats.map(|s| s.food_servings),
                            stats.map(|s| s.unmet_food)
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod routine_tests {
    use super::*;
    use crate::circulation::PRODUCER;

    #[test]
    fn preferences_hardship_and_routine_persistence() {
        let mut reserved = residents(42)[0];
        reserved.dispositions.sociability = Score(0);
        reserved.dispositions.routine_preference = Score(100);
        reserved.psychology = Psychology {
            stress: Score(20),
            perceived_security: Score(80),
            belonging: Score(50),
            energy: Score(80),
            optimism: Score(80),
        };
        let mut outgoing = reserved;
        outgoing.dispositions.sociability = Score(100);
        let mut a = RoutineHistory::default();
        let mut b = RoutineHistory::default();
        let mut c = RoutineHistory::default();
        a.plan(&reserved, 0, 1, Some(PRODUCER));
        b.plan(&outgoing, 0, 1, Some(PRODUCER));
        c.plan(&outgoing, 100, 1, Some(PRODUCER));
        let ar = a.recent().back().unwrap().hours;
        let br = b.recent().back().unwrap().hours;
        let cr = c.recent().back().unwrap().hours;
        assert!(br.social > ar.social);
        assert!(cr.rest > br.rest);
        for day in 2..=90 {
            b.plan(&outgoing, 0, day, Some(PRODUCER));
        }
        assert_eq!(b.recent().back().unwrap().hours, br);
        assert_eq!(b.changes(), 0);
        assert_eq!(b.total_days(), 90);
        assert_eq!(b.recent().len(), MEMORY_DAYS);
        assert_eq!(b.recent().front().unwrap().day, 61);
        assert_eq!(b.totals().iter().sum::<u64>(), 90 * 24);
    }

    #[test]
    fn chunking_restore_and_rejection() {
        let config = Config::default();
        let mut chunked = SocialWorld::with_routines(config, 42).unwrap();
        let mut daily = chunked.clone();
        chunked.apply(Input::Advance(60)).unwrap();
        for _ in 0..60 {
            daily.apply(Input::Advance(1)).unwrap();
        }
        assert_eq!(chunked, daily);
        assert_eq!(&chunked.snapshot()[..8], ROUTINE_MAGIC);
        let before = chunked.clone();
        assert_eq!(chunked.apply(Input::Advance(306)), Err(Reject::Overflow));
        assert!(chunked.apply(Input::SupplyCapacity(13)).is_err());
        assert_eq!(chunked, before);
        assert_eq!(SocialWorld::restore(&chunked.snapshot()).unwrap(), chunked);
        let legacy = SocialWorld::with_experiences(config, 42).unwrap();
        assert_eq!(&legacy.snapshot()[..8], EXPERIENCE_MAGIC);
        assert!(legacy.routine(ResidentId(1)).is_none());
        assert!(chunked.routine(ResidentId(0)).is_none());
    }

    #[test]
    fn matched_routine_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = SocialWorld::with_routines(config, seed).unwrap();
                        let mut baseline = SocialWorld::with_experiences(config, seed).unwrap();
                        for day in 1..=days {
                            if shock && (day == 31 || day == 61) {
                                let capacity = if day == 31 { 3 } else { 12 };
                                world.apply(Input::SupplyCapacity(capacity)).unwrap();
                                baseline.apply(Input::SupplyCapacity(capacity)).unwrap();
                            }
                            world.apply(Input::Advance(1)).unwrap();
                            baseline.apply(Input::Advance(1)).unwrap();
                            assert_eq!(world.economy(), baseline.economy());
                            assert_eq!(world.residents(), baseline.residents());
                            for resident in world.residents() {
                                assert_eq!(
                                    world.history(resident.id),
                                    baseline.history(resident.id)
                                );
                                let routine = world.routine(resident.id).unwrap();
                                let last = routine.recent().back().unwrap();
                                assert_eq!(last.day, day);
                                assert_eq!(last.hours.total(), 24);
                                assert_eq!(last.hours.personal, 2);
                                assert!(last.hours.rest >= 8);
                                assert_eq!(
                                    last.hours.work,
                                    if last.employer.is_some() { 8 } else { 0 }
                                );
                                assert_eq!(routine.total_days(), day);
                                assert_eq!(routine.totals().iter().sum::<u64>(), day * 24);
                                assert_eq!(routine.recent().len(), (day as usize).min(MEMORY_DAYS));
                            }
                            if day == days / 2 {
                                let restored = SocialWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        assert_eq!(SocialWorld::restore(&world.snapshot()).unwrap(), world);
                        println!(
                            "H03_ROW seed={seed} reserve={reserve} days={days} shock={shock} hours={:?} changes={:?} final={:?} economic_equal=true psychology_equal=true replay_equal=true",
                            world.routines.each_ref().map(|r| r.totals()),
                            world.routines.each_ref().map(|r| r.changes()),
                            world.routines.each_ref().map(|r| r.recent().back().unwrap().hours)
                        );
                    }
                }
            }
        }
    }
}
