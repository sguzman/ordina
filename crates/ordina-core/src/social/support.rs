//! H06: consensual nonmaterial support using only unspent social time.
use super::relationships::{SocialNetwork, Tie};
use super::{Psychology, Resident, ResidentId, Score, MEMORY_DAYS};
use std::collections::VecDeque;

const PAIRS: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Adjustment {
    pub relief: u8,
    pub belonging: u8,
    pub fatigue: u8,
}

impl Adjustment {
    pub fn effective(self, base: Psychology) -> Psychology {
        Psychology {
            stress: Score::bounded(i32::from(base.stress.get()) - i32::from(self.relief)),
            belonging: Score::bounded(i32::from(base.belonging.get()) + i32::from(self.belonging)),
            energy: Score::bounded(i32::from(base.energy.get()) - i32::from(self.fatigue)),
            ..base
        }
    }

    fn decay(&mut self) {
        self.relief = self.relief.saturating_sub(1);
        self.belonging = self.belonging.saturating_sub(1);
        self.fatigue = self.fatigue.saturating_sub(2);
    }

    fn receive(&mut self, response: i32) {
        if response >= 15 {
            self.relief = self.relief.saturating_add(4).min(20);
            self.belonging = self.belonging.saturating_add(3).min(20);
        }
    }

    fn help(&mut self) {
        self.fatigue = self.fatigue.saturating_add(3).min(12);
    }
}

/// Private diagnostic inputs of the deciding resident only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    pub sociability: u8,
    pub stress: u8,
    pub energy: u8,
    pub trust: u8,
    pub hardship: Option<u8>,
    pub variation: i32,
    pub score: i32,
}

impl Choice {
    fn own(own: &Resident, tie: Tie, variation: i32) -> Self {
        Self {
            sociability: own.dispositions.sociability.get(),
            stress: own.psychology.stress.get(),
            energy: own.psychology.energy.get(),
            trust: tie.trust,
            hardship: None,
            variation,
            score: 0,
        }
    }

    fn request(own: &Resident, tie: Tie, hardship: u8, variation: i32) -> Self {
        let mut c = Self::own(own, tie, variation);
        c.hardship = Some(hardship);
        c.score = i32::from(c.stress) / 2
            + i32::from(hardship) / 3
            + i32::from(c.sociability) / 4
            + i32::from(c.trust) / 4
            - i32::from(c.energy) / 5
            + variation;
        c
    }

    fn offer(own: &Resident, tie: Tie, variation: i32) -> Self {
        let mut c = Self::own(own, tie, variation);
        c.score = i32::from(c.sociability) / 2 + i32::from(c.energy) / 2 + i32::from(c.trust) / 4
            - i32::from(c.stress) / 2
            + variation;
        c
    }

    fn consent(own: &Resident, tie: Tie, variation: i32) -> Self {
        let mut c = Self::own(own, tie, variation);
        c.score = i32::from(c.trust) / 2 + i32::from(c.sociability) / 3 - i32::from(c.stress) / 5
            + variation;
        c
    }

    fn response(own: &Resident, tie: Tie, variation: i32) -> Self {
        let mut c = Self::own(own, tie, variation);
        c.score = i32::from(c.trust) / 3 + i32::from(c.sociability) / 4 - i32::from(c.stress) / 4
            + variation;
        c
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    NoRequest,
    NotOffered,
    Refused,
    Helpful,
    Neutral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opportunity {
    pub recipient: ResidentId,
    pub helper: ResidentId,
    pub remaining_before: [u8; 2],
    pub request: Choice,
    pub offer: Option<Choice>,
    pub consent: Option<Choice>,
    pub response: Option<Choice>,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub requests: u64,
    pub offers: u64,
    pub refused: u64,
    pub helpful: u64,
    pub neutral: u64,
}

impl Counts {
    pub fn accepted(self) -> u64 {
        self.helpful + self.neutral
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportDay {
    pub day: u64,
    pub available: [u8; 3],
    pub unused: [u8; 3],
    pub opportunities: Vec<Opportunity>,
    pub before: [Adjustment; 3],
    pub after: [Adjustment; 3],
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SupportLayer {
    adjustments: [Adjustment; 3],
    counts: Counts,
    helped_hours: [u64; 3],
    received_hours: [u64; 3],
    unused_hours: [u64; 3],
    recent: VecDeque<SupportDay>,
}

impl SupportLayer {
    pub fn adjustment(&self, id: ResidentId) -> Option<Adjustment> {
        if !(1..=3).contains(&id.0) {
            return None;
        }
        Some(self.adjustments[(id.0 - 1) as usize])
    }

    pub fn counts(&self) -> Counts {
        self.counts
    }

    pub fn helped_hours(&self) -> [u64; 3] {
        self.helped_hours
    }

    pub fn received_hours(&self) -> [u64; 3] {
        self.received_hours
    }

    pub fn unused_hours(&self) -> [u64; 3] {
        self.unused_hours
    }

    pub fn recent(&self) -> &VecDeque<SupportDay> {
        &self.recent
    }

    pub(super) fn advance(
        &mut self,
        seed: u64,
        residents: &[Resident; 3],
        hardship: [u8; 3],
        network: &SocialNetwork,
    ) {
        let social = network.recent().back().expect("completed social day");
        let day = social.day;
        let before = self.adjustments;
        for adjustment in &mut self.adjustments {
            adjustment.decay();
        }
        let available = social.unused;
        let mut unused = available;
        let mut used = [false; 3];
        let mut opportunities = Vec::with_capacity(3);
        for offset in 0..3 {
            let pair = (offset + (day % 3) as usize) % 3;
            let (mut r, mut h) = PAIRS[pair];
            if day.is_multiple_of(2) {
                std::mem::swap(&mut r, &mut h);
            }
            if unused[r] == 0 || unused[h] == 0 || used[r] || used[h] {
                continue;
            }
            let recipient = &residents[r];
            let helper = &residents[h];
            let rh = network.tie(recipient.id, helper.id).unwrap();
            let hr = network.tie(helper.id, recipient.id).unwrap();
            let variation = |stage: u64| {
                let domain = 0x4830_3600_0000_0000u64
                    ^ day.wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    ^ ((pair as u64) << 8)
                    ^ stage;
                (crate::mix(seed ^ domain) % 41) as i32 - 20
            };
            let request = Choice::request(recipient, rh, hardship[r], variation(0));
            let mut opportunity = Opportunity {
                recipient: recipient.id,
                helper: helper.id,
                remaining_before: [unused[r], unused[h]],
                request,
                offer: None,
                consent: None,
                response: None,
                outcome: Outcome::NoRequest,
            };
            if request.score >= 35 {
                self.counts.requests += 1;
                let offer = Choice::offer(helper, hr, variation(1));
                opportunity.offer = Some(offer);
                opportunity.outcome = Outcome::NotOffered;
                if offer.score >= 40 {
                    self.counts.offers += 1;
                    let consent = Choice::consent(recipient, rh, variation(2));
                    opportunity.consent = Some(consent);
                    if consent.score >= 25 {
                        let response = Choice::response(recipient, rh, variation(3));
                        opportunity.response = Some(response);
                        if response.score >= 15 {
                            self.counts.helpful += 1;
                            opportunity.outcome = Outcome::Helpful;
                        } else {
                            self.counts.neutral += 1;
                            opportunity.outcome = Outcome::Neutral;
                        }
                        self.adjustments[r].receive(response.score);
                        self.adjustments[h].help();
                        unused[r] -= 1;
                        unused[h] -= 1;
                        used[r] = true;
                        used[h] = true;
                        self.received_hours[r] += 1;
                        self.helped_hours[h] += 1;
                    } else {
                        self.counts.refused += 1;
                        opportunity.outcome = Outcome::Refused;
                    }
                }
            }
            opportunities.push(opportunity);
        }
        for (total, hours) in self.unused_hours.iter_mut().zip(unused) {
            *total += u64::from(hours);
        }
        if self.recent.len() == MEMORY_DAYS {
            self.recent.pop_front();
        }
        self.recent.push_back(SupportDay {
            day,
            available,
            unused,
            opportunities,
            before,
            after: self.adjustments,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regional::{Config, Input};
    use crate::social::{residents, SocialWorld};

    #[test]
    fn bounded_adjustments_cost_and_decay() {
        let mut receiver = Adjustment::default();
        let mut helper = receiver;
        receiver.receive(14);
        assert_eq!(receiver, Adjustment::default());
        for _ in 0..30 {
            receiver.receive(15);
            helper.help();
        }
        assert_eq!((receiver.relief, receiver.belonging), (20, 20));
        assert_eq!(helper.fatigue, 12);
        let base = residents(42)[0].psychology;
        let effective = receiver.effective(base);
        assert!(effective.stress.get() <= base.stress.get());
        assert!(effective.belonging.get() >= base.belonging.get());
        assert!(helper.effective(base).energy.get() <= base.energy.get());
        for _ in 0..20 {
            receiver.decay();
            helper.decay();
        }
        assert_eq!(receiver, Adjustment::default());
        assert_eq!(helper, Adjustment::default());
        assert_eq!(receiver.effective(base), base);
    }

    #[test]
    fn consent_helpful_neutral_and_isolation() {
        let mut people = residents(42);
        for r in &mut people {
            r.dispositions.sociability = Score(60);
            r.psychology.energy = Score(85);
            r.psychology.stress = Score(50);
        }
        let mut network = SocialNetwork::default();
        network.advance(0, 1, &people, [0, 0, 0]);
        let mut layer = SupportLayer::default();
        layer.advance(0, &people, [100; 3], &network);
        assert_eq!(layer.counts(), Counts::default());
        assert_eq!(layer.adjustments, [Adjustment::default(); 3]);
        // Plenty of residual time even if H04 consumes one hour.
        network.advance(0, 2, &people, [3, 3, 0]);
        let original = layer;
        for wanted in [Outcome::Helpful, Outcome::Neutral, Outcome::Refused] {
            let found = (0..1024).find_map(|seed| {
                let mut candidate = original.clone();
                candidate.advance(seed, &people, [100; 3], &network);
                let matching = candidate
                    .recent()
                    .back()
                    .unwrap()
                    .opportunities
                    .iter()
                    .any(|op| op.outcome == wanted);
                matching.then_some(candidate)
            });
            let candidate = found.expect("controlled outcome must be reachable");
            let day = candidate.recent().back().unwrap();
            let accepted = wanted != Outcome::Refused;
            assert_eq!(candidate.counts().accepted(), u64::from(accepted));
            assert_eq!(candidate.counts().refused, u64::from(!accepted));
            assert_eq!(
                candidate.helped_hours().iter().sum::<u64>(),
                u64::from(accepted)
            );
            assert_eq!(
                candidate.received_hours().iter().sum::<u64>(),
                u64::from(accepted)
            );
            assert_eq!(
                day.after.iter().map(|a| u64::from(a.fatigue)).sum::<u64>(),
                if accepted { 3 } else { 0 }
            );
            assert_eq!(
                day.after.iter().map(|a| u64::from(a.relief)).sum::<u64>(),
                if wanted == Outcome::Helpful { 4 } else { 0 }
            );
        }
        let high = Choice::request(&people[0], Tie::default(), 100, 0);
        let low = Choice::request(&people[0], Tie::default(), 0, 0);
        assert!(high.score > low.score);
        assert!(Choice::offer(&people[1], Tie::default(), 0)
            .hardship
            .is_none());
    }

    #[test]
    fn chunking_restore_and_rejection() {
        let config = Config::default();
        let mut world = SocialWorld::with_support(config, 42).unwrap();
        let mut daily = world.clone();
        world.apply(Input::Advance(60)).unwrap();
        for _ in 0..60 {
            daily.apply(Input::Advance(1)).unwrap();
        }
        assert_eq!(world, daily);
        assert_eq!(&world.snapshot()[..8], b"ORDSOC06");
        let before = world.clone();
        assert!(world.apply(Input::Advance(306)).is_err());
        assert!(world.apply(Input::SupplyCapacity(13)).is_err());
        assert_eq!(world, before);
        assert_eq!(SocialWorld::restore(&world.snapshot()).unwrap(), world);
        assert!(SocialWorld::with_beliefs(config, 42)
            .unwrap()
            .support()
            .is_none());
    }

    #[test]
    fn matched_support_evidence() {
        for seed in [0, 1, 42] {
            for reserve in [1500, 20_000] {
                for days in [90, 365] {
                    for shock in [false, true] {
                        let config = Config {
                            regional_cash: reserve,
                            ..Config::default()
                        };
                        let mut world = SocialWorld::with_support(config, seed).unwrap();
                        let mut baseline = SocialWorld::with_beliefs(config, seed).unwrap();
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
                            assert_eq!(world.beliefs(), baseline.beliefs());
                            let layer = world.support().unwrap();
                            let network = world.network().unwrap();
                            let last = layer.recent().back().unwrap();
                            assert_eq!(last.day, day);
                            assert_eq!(last.available, network.recent().back().unwrap().unused);
                            assert_eq!(layer.recent().len(), (day as usize).min(MEMORY_DAYS));
                            let mut used = [0u8; 3];
                            for op in &last.opportunities {
                                assert_ne!(op.recipient, op.helper);
                                assert!(op.remaining_before.iter().all(|&h| h > 0));
                                if matches!(op.outcome, Outcome::Helpful | Outcome::Neutral) {
                                    assert!(op.request.score >= 35);
                                    assert!(op.offer.unwrap().score >= 40);
                                    assert!(op.consent.unwrap().score >= 25);
                                    assert!(op.response.is_some());
                                    used[(op.recipient.0 - 1) as usize] += 1;
                                    used[(op.helper.0 - 1) as usize] += 1;
                                }
                            }
                            for (i, r) in world.residents().iter().enumerate() {
                                assert_eq!(world.history(r.id), baseline.history(r.id));
                                assert_eq!(world.routine(r.id), baseline.routine(r.id));
                                assert!(used[i] <= 1);
                                assert_eq!(last.available[i], last.unused[i] + used[i]);
                                assert_eq!(
                                    network.unused_hours()[i],
                                    layer.helped_hours()[i]
                                        + layer.received_hours()[i]
                                        + layer.unused_hours()[i]
                                );
                                let a = layer.adjustment(r.id).unwrap();
                                assert!(a.relief <= 20 && a.belonging <= 20 && a.fatigue <= 12);
                                assert_eq!(
                                    world.effective_psychology(r.id).unwrap(),
                                    a.effective(r.psychology)
                                );
                            }
                            assert_eq!(
                                layer.helped_hours().iter().sum::<u64>(),
                                layer.counts().accepted()
                            );
                            assert_eq!(
                                layer.received_hours().iter().sum::<u64>(),
                                layer.counts().accepted()
                            );
                            if day == days / 2 {
                                let restored = SocialWorld::restore(&world.snapshot()).unwrap();
                                assert_eq!(world, restored);
                                world = restored;
                            }
                        }
                        assert_eq!(SocialWorld::restore(&world.snapshot()).unwrap(), world);
                        let layer = world.support().unwrap();
                        println!(
                            "H06_ROW seed={seed} reserve={reserve} days={days} shock={shock} counts={:?} helped={:?} received={:?} unused={:?} adjustments={:?} base={:?} effective={:?} economic_equal=true prior_social_equal=true replay_equal=true",
                            layer.counts(),
                            layer.helped_hours(),
                            layer.received_hours(),
                            layer.unused_hours(),
                            layer.adjustments,
                            world.residents().map(|r| r.psychology),
                            world.residents().map(|r| world.effective_psychology(r.id).unwrap())
                        );
                    }
                }
            }
        }
    }
}
