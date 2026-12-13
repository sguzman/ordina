# E11 — Causal economic observability

E07–E10 have added private accounting and policy experiments. E11 must turn those records into explanations that distinguish what happened from why it happened, and observed trajectories from counterfactuals.

## Scope

Add a deterministic, read-only causal trace over an observed event/receipt window. It should explain a small set of bounded outcomes (household food shortfall, unpaid bills, business shift cessation, provider liquidity distress and loan default) by tracing only explicit prerequisites and ledger-backed events: available cash, posted price, inventory, purchase rejection, input capacity, operating costs, wages, funded demand, credit approval, installment failure and debt balance. Include chronology and account/commodity identity; retain a direct link to the source event/receipt sequence. Do not claim a causal relationship when the model has only a correlation or when a necessary cause is not recorded; return "insufficient evidence" with missing dependencies.

## Required separation

- **Observed:** direct journal entries, state transitions and stock-flow balances.
- **Mechanistic explanation:** a documented rule path actually executed by the simulation.
- **Counterfactual:** a separate deterministic replay that changes exactly one policy/input, explicitly labeled as a model counterfactual, never a fact about the observed world.
- **Unresolved:** missing provenance, competing explanations, hidden initial conditions or non-identifiable effects.

## Gates

- Preserve ORDE0005–0009 byte formats, behavior and prior evidence; introduce no changes to economic behavior.
- Trace every displayed amount to account/receipt/event IDs and day; reject mismatched or incomplete checkpoints.
- Include positive and negative examples: food stockout vs affordability failure; business operating-cash failure vs no demand; loan default vs no qualifying credit; provider cash concentration vs an unspent account stock. Never infer intent or welfare from balances alone.
- Add invariant checks for cash, inventories, loans, wages, bills, provider flows and household outcomes. Do not conflate event counts with unique people.
- Re-run the E07–E10 evidence fixtures and strict host/Nix CI; repeated trace outputs must be byte-identical. Public summaries must exclude private household identifiers and account-level sensitive details; only aggregate, consent-safe metrics.
- No new UI, graphics, calibrated policy recommendation or claim that correlation proves causation. E12 remains the owner-review stop gate.

Status: candidate implementation added as ORDE0010; strict CI pending. ORDE0010 adds only per-meal FoodShortfall diagnostic events to the ORDE0009 economic policy. All prior snapshot formats and event trajectories remain unchanged. Findings separately label observed outcomes and mechanistic or unresolved explanations. The paired counterfactual API requires identical opening checkpoints, equal horizons, and exactly one differing non-time input; results are explicitly labelled Counterfactual and never mixed into observed findings. Old policies can report aggregate household shortfall but explicitly mark meal-level provenance unavailable. Provider shortfall cause and exact unpaid bill portions remain unresolved when required pre-event state is not recorded.

## Verified implementation and evidence

Strict [CI 49055732831](https://github.com/sguzman/ordina/actions/runs/49055732831) at 99569eccb4938e24b1eee34a2991dcae8fdb4e5a passed host and pinned Nix, 56 core tests + 3 integration tests on each toolchain. Four E11 trace outputs reproduced byte-for-byte across repeated runs and matched across toolchains. [Structured evidence](E11_EVIDENCE.json).

ORDE0010 adds only private per-meal shortfall instrumentation; ORDE0005–0009 retain their prior snapshot formats and trajectories. Findings label outcome as Observed and explanations as Mechanistic or Unresolved. Paired counterfactuals require the same opening checkpoint, equal horizon, and exactly one differing non-time input; the result is labelled Counterfactual and includes event/receipt source ranges. The 30-day controlled example (supply capacity 0 vs 3) changes food servings 0→78, unmet 180→102, jobless days 30→17, producer shifts 0→13, wages840→1048 and bill arrears delta32→7. This is a synthetic model counterfactual, not a historical claim.

Known unresolved gaps remain: provider pre-order cash/stock snapshots and per-due unpaid bill amounts. These are surfaced as unresolved; no inferred causal labels. E11 complete.
