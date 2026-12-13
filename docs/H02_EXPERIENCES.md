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

## Candidate equations and evidence

Each completed day records own food, paid income, employment assignment, bill balances and inclusive source event-ID range. Hardship burden B = 12 × missed servings (max2) + 8 if no assignment + 4 if no paid income + 4 if either bill arrears balance rose. H' = clamp(H − ceil(H/8) + B, 0, 100). Stress target = 15 + H' × (50 + stress sensitivity)/100. Security target = 85 − 3H'/4; energy = 80 − H'/2 − 10 × missed servings; optimism = 80 − 3H'/5. Targets clamp to 0..100; each score moves by sign(target − score) × max(1, floor(abs(target − score)/8)), staying unchanged when equal. Belonging unchanged. All division is integer floor except hardship decay ceiling. This is a deliberately bounded heuristic, not a psychological theory or medical scale. Job assignment is not actual completed work, and payment is not wage accrual. Rising arrears are recorded, not treated as evidence of intent or as a diagnosis.

Recent memory retains 30 days, including before/after psychology and hardship, with cumulative total and positive-burden days. ORDSOC02 replay reconstructs both economic and social state from canonical economic input stream, using daily advance. The ORDSOC01 envelope and behavior stay unchanged. No social or economic feedback. Candidate tests: identical experience/different sensitivity, 30-day hardship then 60-day recovery, memory eviction, chunked replay, atomic rejection, and 24 matched seed/reserve/horizon/shock rows with exact daily economic equality. CI pending.

## Verified results

[Strict CI #76](https://github.com/sguzman/ordina/actions/runs/49063653003) at e91a278a56edc2e9e183a7748b06bda163b889df: 63 core + 3 integration tests per toolchain; 24 exact repeated rows match across host/Nix. [Evidence](H02_EVIDENCE.json). Seed0, high reserves, resident1: initial stress27, normal day60/90/365 stress15; temporary supply shock day60 stress99, day90 stress24, day365 stress15. Low reserves 365-day normal and shock cases end with all three stress100, hardship100 for seed0. Saturation can erase disposition differences under extreme persistent adversity; synthetic heuristic limitation, no tuning in this tranche. Direct controlled sensitivity and gradual recovery tests passed. Memory bounded at 30, cumulative experience days equal elapsed days, belonging unchanged, economic equality exact. H02 complete.
