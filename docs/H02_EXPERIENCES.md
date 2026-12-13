# H02 — Experiences and psychological dynamics

## Bounded design

Keep H01 and its ORDSOC01 replay semantics unchanged. Introduce an opt-in ORDSOC02 policy wrapping the same authoritative ORDE0010 economy. Each simulated day observes only the resident's own economic circumstances: actual consumed/missed food, employment, earned cash income, bill arrears changes. A daily experience record includes day and resident identity, exact observed values, and before/after psychological state. Own-household observation is not knowledge of others. Retain a bounded recent memory (30 days per resident) and a decaying integer hardship accumulator; retain cumulative experience counts. Do not claim memories represent clinical symptoms.

Update bounded integer scores using explicit synthetic equations with disposition sensitivity, gradual movement and recovery. Distinguish a bad day from persistent adversity. Belonging stays unchanged until actual social interaction is modeled. Avoid invented causal effects from balance alone. No economic feedback, new money, new occupations or social interactions yet.

Reconstruct mutable state by replaying the exact canonical economic input stream from genesis (advance one day at a time); compare full economic and social state after restore. Preserve ORDSOC01 bytes and immutable behavior. Validate advance horizon before changing either state, and reject malformed envelopes or invalid inputs atomically. Administrative trace contains private household data; no public projection of it.

## Gates

- Direct controlled tests: identical experience and initial psychology with different stress sensitivity yield distinct bounded updates; sustained hardship increases stress and decreases security relative to recovery; memory bounded and old records evicted; repeated restoration does not duplicate experiences; rejected inputs atomic.
- Matched 90/365-day baselines and temporary supply disruption, 2 reserves and 3 seeds, H02 active; compare the same economic trajectory with unwrapped ORDE0010, test chunked vs daily advance and midpoint replay. Report resident-level psychological outcomes, unmet food, recent memory size and cumulative experience counts; inspect both improvement and non-recovery. No clinical or empirical calibration claim.
- Strict host/Nix and existing H01/E01–E12 regressions; repeated exact rows, archive before H03.

Status: active design; implementation pending.
