# E06 — Integrated economic review

Final authorized economic-depth campaign. No model changes: uses exact verified ORDE0005 RegionalEconomy. Prior regressions remain. Engineering ensemble, not stochastic sampling or empirical validation.

## Design

Full factorial: 3 deterministic sensitivity profiles × 2 household opening budget distributions × 2 horizons (90,365) × 5 modes (normal, supply, demand, credit-open, credit-closed) × 2 player policies (idle, ordinary purchases) = 120 cases. Additional 12 matched reserve cases (3 seeds × 2 budgets × normal/credit-open, 365 days, idle) lower regional opening cash from20000 to1500. Total132. Household budgets [8,40,100] and [49,49,50], both148 units. Firms opening cash100 each, lender300, credit limit240, player100. Normal boundary defaults remain as in E05.

| Seed | Day15 delivery pulse | Shock days inclusive | Supply capacity | Demand goods/service | Input cost |
|---|---:|---|---:|---|---:|
|0|12 (no change)|31–60|0|0/0|8|
|7|6|33–62|3|1/2|6|
|42|0|35–64|6|2/4|10|

The day15 pulse resets at day16; normal means no sustained shock, not necessarily perfectly constant conditions. Profiles intentionally vary timing and severity together, so cross-seed differences do not isolate one factor. Same seed/budget/horizon/reserve controls in paired modes and player comparisons. Credit-closed temporarily disallows new loans during cost shock, restores access afterward. Loan terms not configurable in ORDE0005. Active player queues3 units alternating milk/bread every7 days starting day1, attempts continue when cash exhausted, actual receipts and failures recorded. No cash injection. All effective scenario parameters included in each row; inherited constants documented in E03–E05.

## Verification and measurements

Daily full stock-flow and obligation reconciliation; independent per-day reconstruction of published raw arrivals, export requests and deliveries, quotes and opening stock from events; public whitelist and evidence/time validation, midpoint snapshot restore and continue, final full replay from genesis. Player actual cash, stock, shared quote and receipts checked. Output stable E06_ROW records with explicit arrays, E06_COMPLETE gate; repeat entire ensemble and compare stdout. Runtime measured separately using Bash time (debug executable, includes midpoint and final replay and stdout serialization; excludes repeated invocation and compilation). Existing CI host and pinned Nix both run all checks.

Per-run metrics: final and last30-day food, employment, wages, household income/cash/food/unmet/arrears/services, firm cash, net financial position (not full balance sheet), loan origination/outstanding/interest/default, quotes and range, inventory, provider receipts, actual regional physical and monetary flows, player outcome counts/spending/prices, event and transaction counts, checkpoint bytes, cash total. Record failed hypotheses as findings; do not tune away long-run exhaustion or service failure. Evaluate region cash reserve, initial wealth, player intervention and credit timing. Fixed allocation ordering, one lender/loan, provider receipts retained, no service restart funding, synthetic prices, duplicated versioned fixtures, aggregate region, no true housing/utility service model, daily timing and no physical game remain known limitations. Evidence and audit conclusions pending CI.

```sh
nix develop --command cargo run --locked -p ordina-cli -- economic-review
nix develop --command bash scripts/check.sh
```

Stop after verified E06 and seek owner assessment before any additional campaign.

## Initial measured evidence
[CI 49029897024](https://github.com/sguzman/ordina/actions/runs/49029897024) passed both toolchains after temporary candidate formatting. All 132 records identical across toolchains, with full repeated stdout checks, public audits and checkpoint/replay. [Machine-readable evidence](E06_EVIDENCE.json) includes every row, paired contrasts, and measured timing. Final strict CI and conclusions pending.
