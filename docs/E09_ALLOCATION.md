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

## Candidate implementation

ORDE0007 phased fixed and ORDE0008 rotated both enable E08 recirculation. Legacy ORDE0005/6 retain exact player-first and per-household food/bill/service ordering through extracted helpers. New policies first execute one atomic player order and one serving opportunity per household in four slots; then one serving per household in three slots; then settle other household needs in fixed identity order. Rotated offsets are (day-1)%4 and (day-1)%3 respectively; fixed offsets zero. Inactive player slot is a no-op. RetailTurn events record positions even for an inactive player. Same price, stock, transaction and substitution rules; no employment or credit changes. Three-way comparison isolates phase ordering from rotation. 24 cases: 90/365 days × normal or supply capacity3 during days31–60 × idle or player order3 alternating milk/bread every seven days × three policies with equal-total near-equal opening household budgets [49,49,50]. Direct stock test places one milk unit with equal household cash and no player order; verifies three different recipients and no inventory creation. Strict CI pending.

## Verified results

Strict [CI 49048106940](https://github.com/sguzman/ordina/actions/runs/49048106940) at 32c03a7b8fadb6b9b6b910b7e88eaaef7f97d920 passed 52 tests, prior regressions and all 24 repeated matched rows, exact host/Nix agreement. [Evidence](E09_EVIDENCE.json) includes complete household and account results and raw rows. Annual normal active-player food2172 in all policies; household unmet [0,6,12] legacy versus [6,6,6] in both phased policies. Annual constrained active-player food2072 and jobless17 in all; unmet [32,40,46] legacy, [39,39,40] phased fixed, [40,39,39] rotated. At 90 days constrained active-player food422/422/425, player successes6/6/5; rotation changes timing of successful purchase, annual successes all6. Idle annual normal2190 and constrained2088 food identical. Primary distributional improvement attributable to rounds/phase change rather than rotation. The two phased policies hold non-food settlement order fixed; differences relative to legacy also incorporate phase order. No universal fairness or optimal policy claim. Direct equal-cash single-unit test passed. E09 complete.
