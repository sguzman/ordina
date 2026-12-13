# E10 — Business distress and recovery

E07–E09 expose a persistent low-reserve failure: service business cash falls below operating cost, households exhaust purchasing power, while producer and providers retain cash. E08 modestly delays collapse; E09 changes distribution without creating resources. E10 tests finite contractual business recovery, not automatic rescue.

## Candidate scope

Inspect existing credit, operating-cost, wage arrears and producer loan behavior first. Design an opt-in successor policy that supports service business liquidity separately from producer obligations, with finite lender cash, explicit borrower identity, capped principal, repayment schedule, interest and default accounting. A distressed business may apply when it cannot fund a viable shift and has a documented prospective demand signal (e.g. funded outstanding provider service demand or affordable regional orders); a loan never fabricates jobs or demand. Avoid unconditional recurring rescue; distinguish delinquency, liquidity constraint, structural insolvency and debt service burden. No negative cash or invisible transfers. If no credible demand exists, permit failure to persist. Consider bounded restructuring only if explicit and testable; do not erase old debt.

## Gates

- Preserve ORDE0005–0008 legacy formats, trajectories and evidence. Version new policy; use one authoritative ledger and reconcile each borrower and shared lender independently.
- Direct tests for insufficient lender funds, no viable demand, competing loan requests, successful funded restart, repayment and default; reject invalid actions atomically. No duplicated loan funding or implicit grants.
- Matched legacy credit vs recovery policy with identical allocation/recirculation, normal and low regional reserves, temporary supply shock and credit closure; 90/365-day horizons. Distinguish short-lived restart from durable recovery; measure actual shifts, household food, wages, unmet demand, outstanding principal/interest, defaults and closing cash.
- Track operating cash and debt separately, check provider, household, wage, regional and physical invariants, deterministic replay, strict host/Nix and archive full evidence. No empirical or guaranteed-solvency claims. E11 follows verified E10; E12 stop gate.
- Design details and thresholds provisional; do not change prior policies to improve results.

Status: active design, implementation pending.
