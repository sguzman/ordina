# E12 — Integrated resilience review and owner stop gate

## Purpose

Consolidate E07–E11 into one reproducible review of the economic simulation. This is the final approved tranche and must stop for owner inspection after evidence and regression gates pass. Do not expand the model, tune parameters to improve results, or begin graphics/gameplay work.

## Required integrated review

1. **Version compatibility:** verify ORDE0005–ORDE0010 snapshot identity, restore/replay equality, event and receipt prefixes, and exact legacy trajectories. ORDE0010 may add diagnostic events only; no economic behavior change.
2. **Accounting:** re-run cash, inventory, wage, bill, provider, household and both borrower debt invariants across all archived E07–E11 cases. Ensure every successful trade event maps to exactly one receipt and failed trades carry no receipt.
3. **Matched policy matrix:** compare legacy, recirculation, phased allocation, rotated allocation and recovery policies under normal reserves, low reserves, temporary supply interruption, temporary export/credit closure, and zero initial service-business cash. Use the exact previously archived inputs and horizons; add only minimal cross-policy combinations needed to detect interactions.
4. **Distribution:** retain per-household food, unmet needs, income, bill arrears and substitutions in private evidence. Public summaries remain aggregate-only. Distinguish total production from allocation and affordability.
5. **Resilience:** separate liquidity from solvency; report temporary restart, repayment, default, provider shortfall, cash concentration, and whether late-window operations persist. Do not equate a loan or additional shifts with durable recovery.
6. **Causal claims:** include E11 observed/mechanistic/unresolved labels and the one-input counterfactual protocol. Counterfactuals are never described as observed history. Keep provider cash/stock and unpaid-bill provenance gaps explicit.
7. **Reproducibility:** run each retained evidence campaign twice; compare deterministic outputs byte-for-byte; compare host and pinned Nix results; run strict formatting, Clippy, unit/integration tests and existing regressions.
8. **Report:** write a concise integrated report with methods, parameter assumptions, key results, failed hypotheses, unresolved limitations, version matrix and exact CI links. Do not claim empirical calibration or universal policy validity.

## Stop conditions

- Any legacy replay or accounting invariant fails: stop and fix before review.
- Any evidence mismatch across repeated runs or host/Nix: stop and resolve.
- Any result that depends on an undocumented assumption: document it or mark unresolved.
- Once all gates pass, archive the report and evidence index, mark E12 complete, and stop. Human review is then required before any further simulation-policy changes or presentation/gameplay integration.

Status: active; implementation/review pending.

## Executed integrated review matrix

Candidate E12 implementation is a test-only review module. It does not change economic behavior. The 48-case matrix covers six snapshot policies (ORDE0005–ORDE0010), two reserve levels (1,500/20,000), two horizons (90/365 days), and normal versus a matched 30-day combined supply/export/credit interruption followed by restoration. Every case checks the exact snapshot magic, midpoint restore equality, continued replay equality, balanced state, 11-account audit reconciliation, and food accounting. The strict CI script repeats all 48 rows and compares output byte-for-byte. Host/Nix cross-toolchain equality is checked by the same CI run.

Status: implementation added; strict CI and evidence archival pending. This is the final approved campaign. After passing, archive E12 evidence and integrated report, then stop for owner review.


## Verified result

Strict [CI 49056110223](https://github.com/sguzman/ordina/actions/runs/49056110223) passed host and pinned Nix (57 core + 3 integration tests each). The 48-case matrix repeated byte-for-byte and matched across toolchains. [Full evidence](E12_EVIDENCE.json). Each case checked exact snapshot version magic, midpoint restore, continued replay equality, balanced state, 11-account receipt reconciliation and food accounting. E07–E11 evidence fixtures were rerun twice by the same strict CI script. E12 complete; this is the owner stop gate. See [integrated resilience review](RESILIENCE_REVIEW.md).
