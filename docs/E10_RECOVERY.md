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

## Candidate policy

ORDE0009 enables E08 recirculation, E09 rotation and one service-business restart loan. Apply when service cash cannot fund one shift (16), wages are not in arrears, and a funded prospective current-day demand signal covers that shift. The signal is up to six maintenance units at 3 on weekly procurement days, subject to provider opening cash above its reserve, and residual service export capacity at 5, bounded by current regional cash. It is not a guaranteed order: producer exports and household purchases can change actual demand. Fixed principal48, one-time interest5, weekly principal installment8 plus remaining interest, default after two consecutive missed installments; claims persist and repayment attempts continue. One lifetime draw per borrower. Producer applications have priority; shared lender cash and total outstanding principal cap are checked before draws. Legacy policy unchanged by default. Earned wages retain priority, then old producer loan and service loan servicing before new credit and work. No restructuring/write-off in this bounded candidate. Tests cover demand/funding/credit gates, shared cap, restart and repayment, controlled default (direct debt subtest with explicit drain; not replay evidence). 32 matched cases: normal, supply capacity3 days31–60, joint export/credit closure days31–60, initial service cash0; reserves1500/20000, days90/365, recovery off/on. Last30 service shifts, actual loan balances and private audit recorded. Strict CI pending; thresholds synthetic, no guarantee of durable recovery.

## Verified results

Strict [CI 49054285491](https://github.com/actions/runs/49054285491) at 73f8ff7c4bf82dcc5d4c48585f43ada27476b2c1 passed host and pinned Nix, 52 core tests plus 3 integration tests on each toolchain. All 32 rows repeated identically and matched exactly across host/Nix. [Full structured evidence](E10_EVIDENCE.json).

Key effects: under normal conditions without a service-business cash shortage, the policy does nothing. During a 30-day joint export-demand and credit closure, then reopening, at 365 days with normal regional reserves service shifts rose 48→355, food 1196→2114 (+918), unmet food 994→76, and jobless worker-days 510→51; the 48 principal + 5 interest were repaid. At low reserves the same scenario produced service shifts 48→104, food 581→627, unmet 1609→1563, jobless days 841→804, with debt repaid; effects were materially smaller. Starting service cash at zero, with normal reserves, increased 365-day service shifts 0→365, food 1152→2190 and reduced jobless days 536→0; loan fully repaid. With low reserves, service shifts 0→87, food 541→586, jobless days 881→823; loan repaid. Conversely, low-reserve 365-day normal case ended in default (40 principal outstanding, 38 missed installments), and low-reserve supply shock case defaulted with 48 principal + 5 interest outstanding. E10 demonstrates conditional short-run restart and possible repayment/default, not durable rescue. 90-day joint-closure cases: service shifts 48→80, food372→464, jobless97→51, 16 principal outstanding (low reserves); same service/food/jobless results with normal reserves. No empirical calibration or universal effect claim.

E10 complete. No economic behavior changes after evidence collection.
