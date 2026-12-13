//! H05: bounded, attributed beliefs. No global truth is available to agents.
use super::relationships::{Outcome, SocialDay};
use super::{DailyExperience, Resident, ResidentId, MEMORY_DAYS};
use std::collections::{BTreeMap, VecDeque};

pub const BELIEF_CAPACITY: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    MissedMeal,
    Employed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Proposition {
    pub day: u64,
    pub subject: ResidentId,
    pub topic: Topic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Observation { first_event: u64, last_event: u64 },
    // Explicit experimental testimony, never firsthand.
    Scenario { id: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Claim {
    pub proposition: Proposition,
    pub value: bool,
    pub source: ResidentId,
    pub origin: Origin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evidence {
    pub claim: Claim,
    pub received_day: u64,
    pub speaker: ResidentId,
    pub encounter: Option<usize>,
    pub weight: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Judgment {
    pub value: Option<bool>,
    pub confidence: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Belief {
    evidence: BTreeMap<ResidentId, Evidence>,
}

impl Belief {
    pub fn evidence(&self) -> &BTreeMap<ResidentId, Evidence> {
        &self.evidence
    }

    pub fn judgment(&self, owner: ResidentId) -> Judgment {
        if let Some(e) = self.evidence.get(&owner) {
            if e.claim.proposition.subject == owner
                && matches!(e.claim.origin, Origin::Observation { .. })
                && e.encounter.is_none()
            {
                return Judgment {
                    value: Some(e.claim.value),
                    confidence: 100,
                };
            }
        }
        let mut balance = 0i32;
        for e in self.evidence.values() {
            balance += if e.claim.value {
                i32::from(e.weight)
            } else {
                -i32::from(e.weight)
            };
        }
        Judgment {
            value: if balance == 0 {
                None
            } else {
                Some(balance > 0)
            },
            confidence: if balance == 0 {
                0
            } else {
                (50 + balance.abs() / 4).min(99) as u8
            },
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub observations: u64,
    pub relays: u64,
    pub duplicates: u64,
    pub conflicts: u64,
    pub evictions: u64,
    pub scenario_origins: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Insertion {
    Added,
    Duplicate,
    Conflict,
    FirsthandCorrection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Update {
    pub outcome: Insertion,
    pub evicted: Option<Proposition>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BeliefStore {
    entries: BTreeMap<Proposition, Belief>,
    counts: Counts,
}

impl BeliefStore {
    pub fn entries(&self) -> &BTreeMap<Proposition, Belief> {
        &self.entries
    }

    pub fn counts(&self) -> Counts {
        self.counts
    }

    pub fn judgment(&self, owner: ResidentId, key: Proposition) -> Option<Judgment> {
        self.entries.get(&key).map(|b| b.judgment(owner))
    }

    fn insert(&mut self, owner: ResidentId, e: Evidence) -> Update {
        let key = e.claim.proposition;
        let belief = self.entries.entry(key).or_default();
        let prior = belief.judgment(owner);
        let firsthand = e.claim.source == owner
            && key.subject == owner
            && e.encounter.is_none()
            && matches!(e.claim.origin, Origin::Observation { .. });
        let outcome = if let Some(existing) = belief.evidence.get(&e.claim.source) {
            if existing.claim == e.claim {
                self.counts.duplicates += 1;
                Insertion::Duplicate
            } else if firsthand {
                self.counts.conflicts += 1;
                belief.evidence.insert(e.claim.source, e);
                Insertion::FirsthandCorrection
            } else {
                self.counts.conflicts += 1;
                Insertion::Conflict
            }
        } else {
            let conflict = belief
                .evidence
                .values()
                .any(|old| old.claim.value != e.claim.value);
            belief.evidence.insert(e.claim.source, e);
            if conflict {
                self.counts.conflicts += 1;
                if firsthand && prior.value != Some(e.claim.value) {
                    Insertion::FirsthandCorrection
                } else {
                    Insertion::Conflict
                }
            } else {
                Insertion::Added
            }
        };
        let evicted = if self.entries.len() > BELIEF_CAPACITY {
            self.counts.evictions += 1;
            self.entries.pop_first().map(|(key, _)| key)
        } else {
            None
        };
        Update { outcome, evicted }
    }

    fn observe(&mut self, e: DailyExperience, topic: Topic) -> (Evidence, Update) {
        let claim = Claim {
            proposition: Proposition {
                day: e.day,
                subject: e.resident,
                topic,
            },
            value: match topic {
                Topic::MissedMeal => e.missed_food > 0,
                Topic::Employed => e.employer.is_some(),
            },
            source: e.resident,
            origin: Origin::Observation {
                first_event: e.first_event,
                last_event: e.last_event,
            },
        };
        let evidence = Evidence {
            claim,
            received_day: e.day,
            speaker: e.resident,
            encounter: None,
            weight: 100,
        };
        self.counts.observations += 1;
        (evidence, self.insert(e.resident, evidence))
    }

    fn choose(&self, own: &Resident, trust: u8, draw: u64) -> Option<Claim> {
        // The speaker uses only own preferences, own outgoing trust and own store.
        if draw % 100 >= u64::from(own.dispositions.sociability.get() / 2 + trust / 2) {
            return None;
        }
        let candidates: Vec<_> = self
            .entries
            .values()
            .flat_map(|b| b.evidence.values())
            .filter(|e| {
                self.judgment(own.id, e.claim.proposition)
                    .is_some_and(|j| j.value == Some(e.claim.value))
            })
            .map(|e| e.claim)
            .collect();
        if candidates.is_empty() {
            None
        } else {
            Some(candidates[((draw / 100) % candidates.len() as u64) as usize])
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeliefEvent {
    pub receiver: ResidentId,
    pub evidence: Evidence,
    pub update: Update,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeliefDay {
    pub day: u64,
    pub events: Vec<BeliefEvent>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BeliefLayer {
    stores: [BeliefStore; 3],
    recent: VecDeque<BeliefDay>,
}

impl BeliefLayer {
    pub fn store(&self, id: ResidentId) -> Option<&BeliefStore> {
        if !(1..=3).contains(&id.0) {
            return None;
        }
        Some(&self.stores[(id.0 - 1) as usize])
    }

    pub fn recent(&self) -> &VecDeque<BeliefDay> {
        &self.recent
    }

    pub(super) fn advance(
        &mut self,
        seed: u64,
        residents: &[Resident; 3],
        observations: [DailyExperience; 3],
        social: &SocialDay,
    ) {
        let mut events = Vec::new();
        for (store, observation) in self.stores.iter_mut().zip(observations) {
            for topic in [Topic::MissedMeal, Topic::Employed] {
                let (evidence, update) = store.observe(observation, topic);
                events.push(BeliefEvent {
                    receiver: observation.resident,
                    evidence,
                    update,
                });
            }
        }
        // All speakers select from their pre-relay stores; no same-day cascade.
        let opening = self.stores.clone();
        for (ordinal, encounter) in social.decisions.iter().enumerate() {
            if encounter.outcome != Outcome::Accepted {
                continue;
            }
            let a = (encounter.initiator.0 - 1) as usize;
            let b = (encounter.recipient.0 - 1) as usize;
            let acceptance = encounter
                .acceptance
                .expect("accepted encounter has decision");
            for (from, to, outgoing, credibility) in [
                (a, b, encounter.invitation.tie.trust, acceptance.tie.trust),
                (b, a, acceptance.tie.trust, encounter.invitation.tie.trust),
            ] {
                let draw = crate::mix(
                    seed ^ 0x4830_3500_0000_0000
                        ^ social.day.wrapping_mul(0x9e37_79b9_7f4a_7c15)
                        ^ ((ordinal as u64) << 8)
                        ^ from as u64,
                );
                let Some(claim) = opening[from].choose(&residents[from], outgoing, draw) else {
                    continue;
                };
                let evidence = Evidence {
                    claim,
                    received_day: social.day,
                    speaker: residents[from].id,
                    encounter: Some(ordinal),
                    weight: credibility,
                };
                self.stores[to].counts.relays += 1;
                let update = self.stores[to].insert(residents[to].id, evidence);
                events.push(BeliefEvent {
                    receiver: residents[to].id,
                    evidence,
                    update,
                });
            }
        }
        if self.recent.len() == MEMORY_DAYS {
            self.recent.pop_front();
        }
        self.recent.push_back(BeliefDay {
            day: social.day,
            events,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional::{Config, Input};
    use crate::social::relationships::SocialNetwork;
    use crate::social::{residents, Score, SocialWorld};

    fn observation(day: u64, id: ResidentId) -> DailyExperience {
        DailyExperience {
            day,
            resident: id,
            food_servings: 2,
            missed_food: 0,
            income_received: 0,
            employer: None,
            arrears_before: [0, 0],
            arrears_after: [0, 0],
            first_event: day * 10,
            last_event: day * 10 + 9,
        }
    }

    fn rumor(source: ResidentId, key: Proposition, id: u64) -> Evidence {
        Evidence {
            claim: Claim {
                proposition: key,
                value: true,
                source,
                origin: Origin::Scenario { id },
            },
            received_day: key.day,
            speaker: source,
            encounter: None,
            weight: 80,
        }
    }

    #[test]
    fn conflicting_testimony_duplicate_source_and_firsthand_correction() {
        let owner = ResidentId(1);
        let key = Proposition {
            day: 1,
            subject: owner,
            topic: Topic::MissedMeal,
        };
        let mut store = BeliefStore::default();
        let first = rumor(ResidentId(2), key, 1);
        assert_eq!(store.judgment(owner, key), None);
        assert_eq!(store.insert(owner, first).outcome, Insertion::Added);
        assert_eq!(store.judgment(owner, key).unwrap().value, Some(true));
        let mut duplicate = first;
        duplicate.speaker = ResidentId(3);
        duplicate.encounter = Some(0);
        assert_eq!(store.insert(owner, duplicate).outcome, Insertion::Duplicate);
        assert_eq!(store.entries()[&key].evidence().len(), 1);
        let second = rumor(ResidentId(3), key, 2);
        let previous = store.judgment(owner, key).unwrap();
        store.insert(owner, second);
        assert!(store.judgment(owner, key).unwrap().confidence > previous.confidence);
        let (_, update) = store.observe(observation(1, owner), Topic::MissedMeal);
        assert_eq!(update.outcome, Insertion::FirsthandCorrection);
        assert_eq!(
            store.judgment(owner, key),
            Some(Judgment {
                value: Some(false),
                confidence: 100,
            })
        );
        assert_eq!(store.entries()[&key].evidence().len(), 3);
        assert_eq!(store.counts().duplicates, 1);
        assert_eq!(store.counts().conflicts, 1);
    }

    #[test]
    fn explicit_rumor_fixture_requires_contact_and_retains_origin() {
        let mut people = residents(42);
        for resident in &mut people {
            resident.dispositions.sociability = Score(100);
            resident.psychology.energy = Score(100);
            resident.psychology.stress = Score(0);
        }
        let mut beliefs = BeliefLayer::default();
        let key = Proposition {
            day: 1,
            subject: ResidentId(3),
            topic: Topic::MissedMeal,
        };
        let injected = rumor(ResidentId(1), key, 17);
        beliefs.stores[0].counts.scenario_origins += 1;
        beliefs.stores[0].insert(ResidentId(1), injected);
        let mut network = SocialNetwork::default();
        network.advance(0, 1, &people, [0, 0, 0]);
        beliefs.advance(
            0,
            &people,
            people.map(|r| observation(1, r.id)),
            network.recent().back().unwrap(),
        );
        assert!(beliefs.stores[1].judgment(ResidentId(2), key).is_none());
        assert_eq!(beliefs.stores[1].counts().relays, 0);
        assert_eq!(
            beliefs.stores[2]
                .judgment(ResidentId(3), key)
                .unwrap()
                .value,
            Some(false)
        );
        // Bounded deterministic seed search exercises the real matching and
        // relay pipeline, rather than manually inserting a received claim.
        let (mut beliefs, mut network) =
            (0..256)
                .find_map(|seed| {
                    let mut candidate = beliefs.clone();
                    let mut contacts = network.clone();
                    contacts.advance(seed, 2, &people, [1, 1, 0]);
                    candidate.advance(
                        seed,
                        &people,
                        people.map(|r| observation(2, r.id)),
                        contacts.recent().back().unwrap(),
                    );
                    let transmitted =
                        candidate.recent().back().unwrap().events.iter().any(|e| {
                            e.receiver == ResidentId(2) && e.evidence.claim == injected.claim
                        });
                    transmitted.then_some((candidate, contacts))
                })
                .expect("bounded fixture must find an actual rumor relay");
        assert_eq!(
            beliefs.stores[1]
                .judgment(ResidentId(2), key)
                .unwrap()
                .value,
            Some(true)
        );
        let relay = beliefs.stores[1].entries()[&key].evidence()[&ResidentId(1)];
        assert_eq!(relay.claim, injected.claim);
        assert_eq!(relay.speaker, ResidentId(1));
        assert_eq!(relay.received_day, 2);
        assert_eq!(
            network.recent().back().unwrap().decisions[relay.encounter.unwrap()].outcome,
            Outcome::Accepted
        );
        // A second actual encounter can carry the rumor to its subject.
        // Firsthand truth must survive even when attributed falsehood arrives.
        let (forwarded, contacts) =
            (0..256)
                .find_map(|seed| {
                    let mut candidate = beliefs.clone();
                    let mut contacts = network.clone();
                    contacts.advance(seed, 3, &people, [0, 1, 1]);
                    candidate.advance(
                        seed,
                        &people,
                        people.map(|r| observation(3, r.id)),
                        contacts.recent().back().unwrap(),
                    );
                    let transmitted =
                        candidate.recent().back().unwrap().events.iter().any(|e| {
                            e.receiver == ResidentId(3) && e.evidence.claim == injected.claim
                        });
                    transmitted.then_some((candidate, contacts))
                })
                .expect("bounded fixture must find an actual forwarded rumor");
        beliefs = forwarded;
        network = contacts;
        let relay = beliefs.stores[2].entries()[&key].evidence()[&ResidentId(1)];
        assert_eq!(relay.speaker, ResidentId(2));
        assert_eq!(relay.claim.source, ResidentId(1));
        assert_eq!(
            network.recent().back().unwrap().decisions[relay.encounter.unwrap()].outcome,
            Outcome::Accepted
        );
        assert_eq!(
            beliefs.stores[2]
                .judgment(ResidentId(3), key)
                .unwrap()
                .value,
            Some(false)
        );
        assert_eq!(beliefs.stores[2].counts().conflicts, 1);
    }

    #[test]
    fn capacity_and_replay() {
        let mut store = BeliefStore::default();
        for day in 1..=30 {
            store.observe(observation(day, ResidentId(1)), Topic::MissedMeal);
            store.observe(observation(day, ResidentId(1)), Topic::Employed);
        }
        assert_eq!(store.entries().len(), BELIEF_CAPACITY);
        assert_eq!(store.entries().first_key_value().unwrap().0.day, 19);
        assert_eq!(store.counts().evictions, 36);
        let mut chunked = SocialWorld::with_beliefs(Config::default(), 42).unwrap();
        let mut daily = chunked.clone();
        chunked.apply(Input::Advance(60)).unwrap();
        for _ in 0..60 {
            daily.apply(Input::Advance(1)).unwrap();
        }
        assert_eq!(chunked, daily);
        assert_eq!(&chunked.snapshot()[..8], b"ORDSOC05");
        let before = chunked.clone();
        assert!(chunked.apply(Input::Advance(306)).is_err());
        assert!(chunked.apply(Input::SupplyCapacity(13)).is_err());
        assert_eq!(chunked, before);
        assert_eq!(SocialWorld::restore(&chunked.snapshot()).unwrap(), chunked);
    }

    #[test]
    fn matched_belief_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = SocialWorld::with_beliefs(config, seed).unwrap();
                        let mut baseline = SocialWorld::with_relationships(config, seed).unwrap();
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
                            assert_eq!(world.network(), baseline.network());
                            let layer = world.beliefs().unwrap();
                            let social = world.network().unwrap().recent().back().unwrap();
                            let last = layer.recent().back().unwrap();
                            assert_eq!(last.day, day);
                            assert_eq!(layer.recent().len(), (day as usize).min(MEMORY_DAYS));
                            for event in &last.events {
                                let e = event.evidence;
                                assert_eq!(e.received_day, day);
                                assert!(e.claim.proposition.day <= day);
                                if let Some(index) = e.encounter {
                                    let encounter = social.decisions[index];
                                    assert_eq!(encounter.outcome, Outcome::Accepted);
                                    assert!(event.receiver != e.speaker);
                                    assert!(
                                        (event.receiver == encounter.initiator
                                            && e.speaker == encounter.recipient)
                                            || (event.receiver == encounter.recipient
                                                && e.speaker == encounter.initiator)
                                    );
                                } else {
                                    assert_eq!(event.receiver, e.claim.source);
                                    assert_eq!(e.claim.source, e.claim.proposition.subject);
                                }
                            }
                            for resident in world.residents() {
                                assert_eq!(
                                    world.history(resident.id),
                                    baseline.history(resident.id)
                                );
                                assert_eq!(
                                    world.routine(resident.id),
                                    baseline.routine(resident.id)
                                );
                                let store = layer.store(resident.id).unwrap();
                                assert!(store.entries().len() <= BELIEF_CAPACITY);
                                assert_eq!(store.counts().observations, 2 * day);
                                for (key, belief) in store.entries() {
                                    assert!(belief.evidence().len() <= 3);
                                    assert!(belief.judgment(resident.id).confidence <= 100);
                                    for (source, e) in belief.evidence() {
                                        assert_eq!(*source, e.claim.source);
                                        assert_eq!(*key, e.claim.proposition);
                                        assert!(e.weight <= 100);
                                        assert!(matches!(
                                            e.claim.origin,
                                            Origin::Observation { .. }
                                        ));
                                    }
                                }
                            }
                            if day == days / 2 {
                                let restored = SocialWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        assert_eq!(SocialWorld::restore(&world.snapshot()).unwrap(), world);
                        let layer = world.beliefs().unwrap();
                        let counts = layer.stores.each_ref().map(|s| s.counts());
                        let known_other = std::array::from_fn::<_, 3, _>(|i| {
                            layer.stores[i]
                                .entries()
                                .keys()
                                .filter(|key| key.subject != world.residents()[i].id)
                                .count()
                        });
                        println!(
                            "H05_ROW seed={seed} reserve={reserve} days={days} shock={shock} counts={counts:?} known_other={known_other:?} accepted={} economic_equal=true prior_social_equal=true replay_equal=true",
                            world.network().unwrap().accepted()
                        );
                    }
                }
            }
        }
    }
}
