//! H04: voluntary bilateral encounters and directed relationship histories.
use super::{MEMORY_DAYS, Resident, ResidentId};
use std::collections::VecDeque;

const PAIRS: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];

fn index(from: usize, to: usize) -> usize {
    debug_assert!(from < 3 && to < 3 && from != to);
    from * 2 + if to > from { to - 1 } else { to }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tie {
    pub trust: u8,
    pub familiarity: u8,
    pub affinity: i8,
    pub contacts: u64,
    pub refusals: u64,
    pub last_contact: Option<u64>,
}

impl Default for Tie {
    fn default() -> Self {
        Self {
            trust: 50,
            familiarity: 0,
            affinity: 0,
            contacts: 0,
            refusals: 0,
            last_contact: None,
        }
    }
}

impl Tie {
    fn contact(&mut self, day: u64, response: i32) {
        self.contacts += 1;
        self.last_contact = Some(day);
        self.familiarity = self.familiarity.saturating_add(3).min(100);
        let change = if response >= 8 {
            2
        } else if response <= -8 {
            -3
        } else {
            0
        };
        self.trust = (i32::from(self.trust) + change).clamp(0, 100) as u8;
        self.affinity = (i32::from(self.affinity) + change).clamp(-100, 100) as i8;
    }

    fn decay(&mut self) {
        self.familiarity = self.familiarity.saturating_sub(1);
        self.trust = (i32::from(self.trust) + (50 - i32::from(self.trust)).signum()) as u8;
        self.affinity -= self.affinity.signum();
    }
}

/// Only the deciding resident's own state and outgoing tie enter a decision.
/// The other resident's available hours are advertised to the scheduler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub sociability: u8,
    pub energy: u8,
    pub stress: u8,
    pub tie: Tie,
    pub variation: i32,
    pub score: i32,
}

impl Decision {
    fn willingness(own: &Resident, tie: Tie, variation: i32) -> Self {
        let sociability = own.dispositions.sociability.get();
        let energy = own.psychology.energy.get();
        let stress = own.psychology.stress.get();
        let score = i32::from(sociability) / 2
            + i32::from(energy) / 4
            + i32::from(tie.trust) / 3
            + i32::from(tie.affinity) / 5
            - i32::from(stress) / 3
            + variation;
        Self {
            sociability,
            energy,
            stress,
            tie,
            variation,
            score,
        }
    }

    fn response(own: &Resident, tie: Tie, variation: i32) -> Self {
        let mut result = Self::willingness(own, tie, variation);
        result.score = i32::from(result.sociability) / 4
            + i32::from(result.energy) / 4
            - i32::from(result.stress) / 3
            + i32::from(tie.trust) / 5
            + variation
            - 25;
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    NotInvited,
    Refused,
    Accepted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Encounter {
    pub initiator: ResidentId,
    pub recipient: ResidentId,
    pub available_before: [u8; 2],
    pub invitation: Decision,
    pub acceptance: Option<Decision>,
    pub outcome: Outcome,
    pub responses: Option<[Decision; 2]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialDay {
    pub day: u64,
    pub available: [u8; 3],
    pub unused: [u8; 3],
    pub decisions: Vec<Encounter>,
    /// Ordered 1→2, 1→3, 2→1, 2→3, 3→1, 3→2.
    pub before: [Tie; 6],
    pub after: [Tie; 6],
    /// True only for ties updated by no-contact decay, not an encounter.
    pub decayed: [bool; 6],
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SocialNetwork {
    ties: [Tie; 6],
    accepted: u64,
    refused: u64,
    contact_hours: [u64; 3],
    unused_hours: [u64; 3],
    recent: VecDeque<SocialDay>,
}

impl SocialNetwork {
    pub fn ties(&self) -> &[Tie; 6] {
        &self.ties
    }

    pub fn tie(&self, from: ResidentId, to: ResidentId) -> Option<Tie> {
        if !(1..=3).contains(&from.0) || !(1..=3).contains(&to.0) || from == to {
            return None;
        }
        Some(self.ties[index((from.0 - 1) as usize, (to.0 - 1) as usize)])
    }

    pub fn accepted(&self) -> u64 {
        self.accepted
    }

    pub fn refused(&self) -> u64 {
        self.refused
    }

    pub fn contact_hours(&self) -> [u64; 3] {
        self.contact_hours
    }

    pub fn unused_hours(&self) -> [u64; 3] {
        self.unused_hours
    }

    pub fn recent(&self) -> &VecDeque<SocialDay> {
        &self.recent
    }

    pub(super) fn advance(
        &mut self,
        seed: u64,
        day: u64,
        residents: &[Resident; 3],
        available: [u8; 3],
    ) {
        let before = self.ties;
        let mut unused = available;
        let mut decisions = Vec::with_capacity(3);
        let mut contacted = [false; 6];
        for offset in 0..3 {
            let pair = (offset + (day % 3) as usize) % 3;
            let (mut a, mut b) = PAIRS[pair];
            if day.is_multiple_of(2) {
                std::mem::swap(&mut a, &mut b);
            }
            if unused[a] == 0 || unused[b] == 0 {
                continue;
            }
            let ab = index(a, b);
            let ba = index(b, a);
            let variation = |direction: usize, stage: u64, radius: i32| {
                let domain = 0x4850_3400_0000_0000u64
                    ^ day.wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ ((direction as u64) << 8)
                    ^ stage;
                (crate::mix(seed ^ domain) % (2 * radius + 1) as u64) as i32 - radius
            };
            let invitation =
                Decision::willingness(&residents[a], self.ties[ab], variation(ab, 0, 15));
            let mut encounter = Encounter {
                initiator: residents[a].id,
                recipient: residents[b].id,
                available_before: [unused[a], unused[b]],
                invitation,
                acceptance: None,
                outcome: Outcome::NotInvited,
                responses: None,
            };
            if invitation.score >= 40 {
                let acceptance =
                    Decision::willingness(&residents[b], self.ties[ba], variation(ba, 1, 15));
                encounter.acceptance = Some(acceptance);
                if acceptance.score >= 40 {
                    let ra = Decision::response(&residents[a], self.ties[ab], variation(ab, 2, 30));
                    let rb = Decision::response(&residents[b], self.ties[ba], variation(ba, 2, 30));
                    encounter.outcome = Outcome::Accepted;
                    encounter.responses = Some([ra, rb]);
                    self.ties[ab].contact(day, ra.score);
                    self.ties[ba].contact(day, rb.score);
                    contacted[ab] = true;
                    contacted[ba] = true;
                    unused[a] -= 1;
                    unused[b] -= 1;
                    self.accepted += 1;
                    self.contact_hours[a] += 1;
                    self.contact_hours[b] += 1;
                } else {
                    encounter.outcome = Outcome::Refused;
                    self.refused += 1;
                    self.ties[ab].refusals += 1;
                    self.ties[ba].refusals += 1;
                }
            }
            decisions.push(encounter);
        }
        let mut decayed = [false; 6];
        for (i, tie) in self.ties.iter_mut().enumerate() {
            if !contacted[i] {
                let prior = *tie;
                tie.decay();
                decayed[i] = *tie != prior;
            }
        }
        for (total, hours) in self.unused_hours.iter_mut().zip(unused) {
            *total += u64::from(hours);
        }
        if self.recent.len() == MEMORY_DAYS {
            self.recent.pop_front();
        }
        self.recent.push_back(SocialDay {
            day,
            available,
            unused,
            decisions,
            before,
            after: self.ties,
            decayed,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional::{Config, Input};
    use crate::social::{Psychology, Score, SocialWorld, residents};

    fn sociable() -> [Resident; 3] {
        let mut people = residents(42);
        for person in &mut people {
            person.dispositions.sociability = Score(100);
            person.psychology = Psychology {
                stress: Score(0),
                perceived_security: Score(80),
                belonging: Score(50),
                energy: Score(100),
                optimism: Score(80),
            };
        }
        people
    }

    #[test]
    fn contact_response_bounds_asymmetry_and_decay() {
        let mut a = Tie::default();
        let mut b = a;
        for day in 1..=60 {
            a.contact(day, 20);
            b.contact(day, -20);
        }
        assert_eq!((a.trust, a.familiarity, a.affinity), (100, 100, 100));
        assert_eq!((b.trust, b.familiarity, b.affinity), (0, 100, -100));
        a.decay();
        b.decay();
        assert_eq!((a.trust, a.familiarity, a.affinity), (99, 99, 99));
        assert_eq!((b.trust, b.familiarity, b.affinity), (1, 99, -99));
        assert_eq!(a.last_contact, Some(60));
        a.contact(62, 0);
        assert_eq!(a.last_contact, Some(62));
        assert_eq!(a.contacts, 61);
        assert_eq!(a.trust, 99);
    }

    #[test]
    fn voluntary_matching_and_no_time_means_no_contact() {
        let mut people = sociable();
        let mut network = SocialNetwork::default();
        network.advance(0, 1, &people, [1, 1, 0]);
        assert_eq!(network.accepted(), 1);
        assert_eq!(network.contact_hours(), [1, 1, 0]);
        assert_eq!(network.unused_hours(), [0, 0, 0]);
        let before = *network.ties();
        network.advance(0, 2, &people, [0, 0, 0]);
        assert_eq!(network.accepted(), 1);
        assert!(network.recent().back().unwrap().decisions.is_empty());
        assert!(network.ties()[0].familiarity < before[0].familiarity);
        people[1].dispositions.sociability = Score(0);
        people[1].psychology.energy = Score(0);
        people[1].psychology.stress = Score(100);
        network.advance(0, 3, &people, [1, 1, 0]);
        assert_eq!(network.refused(), 1);
        assert_eq!(network.accepted(), 1);
        assert_eq!(network.recent().back().unwrap().unused, [1, 1, 0]);
        assert_eq!(network.tie(ResidentId(1), ResidentId(1)), None);
        assert_eq!(network.tie(ResidentId(4), ResidentId(1)), None);
        assert_eq!(network.ties()[0].contacts, 1);
    }

    #[test]
    fn chunking_restore_and_rejection() {
        let config = Config::default();
        let mut world = SocialWorld::with_relationships(config, 42).unwrap();
        let mut daily = world.clone();
        world.apply(Input::Advance(60)).unwrap();
        for _ in 0..60 {
            daily.apply(Input::Advance(1)).unwrap();
        }
        assert_eq!(world, daily);
        assert_eq!(&world.snapshot()[..8], b"ORDSOC04");
        let before = world.clone();
        assert!(world.apply(Input::Advance(306)).is_err());
        assert!(world.apply(Input::SupplyCapacity(13)).is_err());
        assert_eq!(world, before);
        assert_eq!(SocialWorld::restore(&world.snapshot()).unwrap(), world);
        assert!(
            SocialWorld::with_routines(config, 42)
                .unwrap()
                .network()
                .is_none()
        );
    }

    #[test]
    fn matched_relationship_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = SocialWorld::with_relationships(config, seed).unwrap();
                        let mut baseline = SocialWorld::with_routines(config, seed).unwrap();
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
                            let network = world.network().unwrap();
                            let last = network.recent().back().unwrap();
                            assert_eq!(last.day, day);
                            assert_eq!(network.recent().len(), (day as usize).min(MEMORY_DAYS));
                            let mut used = [0; 3];
                            let mut pairs = [false; 6];
                            for encounter in &last.decisions {
                                let a = (encounter.initiator.0 - 1) as usize;
                                let b = (encounter.recipient.0 - 1) as usize;
                                assert!(!pairs[index(a, b)]);
                                assert!(!pairs[index(b, a)]);
                                pairs[index(a, b)] = true;
                                pairs[index(b, a)] = true;
                                assert!(encounter.available_before.iter().all(|&v| v > 0));
                                if encounter.outcome == Outcome::Accepted {
                                    used[a] += 1;
                                    used[b] += 1;
                                    assert!(encounter.responses.is_some());
                                } else {
                                    assert!(encounter.responses.is_none());
                                }
                            }
                            for (i, resident) in world.residents().iter().enumerate() {
                                assert_eq!(
                                    world.history(resident.id),
                                    baseline.history(resident.id)
                                );
                                assert_eq!(
                                    world.routine(resident.id),
                                    baseline.routine(resident.id)
                                );
                                let routine = world.routine(resident.id).unwrap();
                                assert_eq!(
                                    last.available[i],
                                    routine.recent().back().unwrap().hours.social
                                );
                                assert_eq!(last.available[i], last.unused[i] + used[i]);
                                assert_eq!(
                                    routine.totals()[5],
                                    network.contact_hours()[i] + network.unused_hours()[i]
                                );
                            }
                            assert_eq!(
                                network.contact_hours().iter().sum::<u64>(),
                                2 * network.accepted()
                            );
                            assert_eq!(
                                network.ties().iter().map(|t| t.contacts).sum::<u64>(),
                                2 * network.accepted()
                            );
                            for tie in network.ties() {
                                assert!(tie.trust <= 100 && tie.familiarity <= 100);
                                assert!((-100..=100).contains(&tie.affinity));
                            }
                            if day == days / 2 {
                                let restored = SocialWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        assert_eq!(SocialWorld::restore(&world.snapshot()).unwrap(), world);
                        let network = world.network().unwrap();
                        println!(
                            "H04_ROW seed={seed} reserve={reserve} days={days} shock={shock} accepted={} refused={} contact_hours={:?} unused_hours={:?} ties={:?} economic_equal=true psychology_equal=true routines_equal=true replay_equal=true",
                            network.accepted(),
                            network.refused(),
                            network.contact_hours(),
                            network.unused_hours(),
                            network.ties()
                        );
                    }
                }
            }
        }
    }
}
