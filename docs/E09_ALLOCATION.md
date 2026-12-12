# E09 — Market allocation and competition

E08 demonstrated that changing financial flows alone is insufficient to resolve all scarcity. E09 tests how access to finite retail inventory depends on purchasing order. Existing household order and player-first ordering are intentional legacy fixtures, not claims about real markets.

## Candidate policy

Introduce opt-in deterministic daily rotation of retail access among households and a bounded player order, with each household receiving one essential purchase opportunity per round (two rounds per day). Prefer actual existing transaction and substitution logic, not fractional food or guaranteed allocations. Keep the player order atomic and governed by the same posted quote and actual stock; record its position and outcomes. Clearly specify whether bill/service settlement occurs after all food rounds or is separately phased; isolate the phase-order change in the comparison where practical. Do not modify employment or credit policy in E09. Preserve household identity and preferences. Do not characterize rotation as universally fair: cash, needs, and purchase sizes still differ.

## Gates

- Preserve ORDE0005 and ORDE0006 exact behavior and archived evidence; version new policies and snapshot semantics, check audit endpoint policy identity.
- Matched fixed vs rotated allocation on same recirculation policy, both idle and player interventions, normal and constrained supply, 90/365 day cases; document each effective input.
- Include direct scarce-stock fixture proving rotation changes which equally eligible household is served without creating stock; bounded deterministic order, no starvation caused solely by constant priority when circumstances otherwise identical, no promise of equal outcomes.
- Track per-household food, unmet needs, substitution, wages, cash, arrears, player order fulfillment, prices, actual transaction failures, and aggregate food. Preserve all physical, financial, wage, bill, debt, regional and provider balances.
- Strict host and pinned Nix, deterministic evidence, full replay/checkpoint, and exact legacy regressions before E10. No empirical fairness claim or graphics. E12 is the owner review gate.

Status: active design, implementation pending.
