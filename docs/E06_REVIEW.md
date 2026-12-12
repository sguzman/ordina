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

## Final verification and findings

Strict [CI 49030047122](https://github.com/sguzman/ordina/actions/runs/49030047122) at d9818204b97c33d6759d0dcda3df5918a8af7cc0: both host and locked Nix passed all 46 unit tests, C01–C06/E01–E06 regressions, 132-case audit, repeat stdout, and both toolchains' full 132 records exactly matched the archived candidate records. No temporary formatting. Strict debug audit real time host 5.847s, Nix 4.627s (includes checkpoint restoration and full replay, not graphics). Largest event history 19,190, largest replay snapshot 10,264 bytes. See [full evidence](E06_EVIDENCE.json).

### 365-day idle scenarios, opening regional reserve 20,000

Ranges across three deterministic profiles and two household budgets; no statistical inference.

| Mode | Food servings (max 2190) | Unemployed worker-days | Final 30 days food (max 180) | Defaults |
|---|---:|---:|---:|---:|
| normal | 2184–2190 | 0–1 | 180–180 | 0–0 |
| supply | 2010–2184 | 1–30 | 180–180 | 0–0 |
| demand | 1201–2184 | 1–508 | 90–180 | 0–0 |
| credit-open | 240–2106 | 14–325 | 0–180 | 1–1 |
| credit-closed | 2034–2064 | 21–26 | 180–180 | 0–0 |

- Normal full-reserve annual cases all achieve 180 servings and zero unemployment in final 30 days; initial pulse can cause small earlier shortfalls. All 12 low-reserve annual cases consume zero food in final 30 days, region closing cash 0–4; no bailout. This is a real stock-flow failure under bounded boundary conditions, not proof of sustainable macroeconomics under general conditions. Regional cash is finite; exports and providers accumulate local cash without an automatic return channel.
- Normal annual cases still leave household 12 with zero cash and 226–241 rent+utility arrears despite full late food. Provider accounts collectively retain 2567–2582 units. Equal opening household wealth alone does not solve recurring income/expense mismatch; allocation priorities and bill rates matter.
- Supply interruption recovers final-month food in all six full-reserve idle annual cases. Demand collapse can eliminate service employment for the rest of the run, with no restart finance. Do not infer irreversible economic decline in general.
- Credit-open vs temporarily closed: 8/12 matched idle full-reserve comparisons have higher food with open credit and 4 lower; all open cases default at least once, none of closed do. Two annual open-credit unequal-budget cases remain at only 240 or 256 food servings. Default flag is historical and some loans fully repay. Closed access is restored after shock; these are credit timing contrasts, not permanent prohibition. One loan/flat charge/priority and small fixed population limit interpretation.
- Player weekly purchase policy yields lower household food in 56/60 matched full-reserve pairs and higher in 4/60; changes range -1845–1796 servings. Largest absolute effects greatly exceed direct player stock, indicating nonlinear feedback and sensitivity to fixed allocation/credit/price thresholds. Do not claim realistic player power; investigate causal traces and thresholds before scaling. Player remains constrained to existing cash, same prices and stock.
- Changing equal-total initial budget distribution changes idle food by -1–1815 and combined closing household arrears by -655–12 across matched full-reserve runs. Opening conditions are important; no statistical population claims.

### Acceptance and limitations

E01–E06 accepted as verified headless experiments. All requested engineering gates met: real economic transaction authority, conservation and reconciliation, adverse and matched scenarios, daily public evidence reconstruction, deterministic seed profiles, budget contrasts, 90/365 horizons, active vs idle, reserve sensitivity, runtime, exact replay and strict dual-toolchain results. The model does not establish empirical realism, fun, spatial movement, real media, or performance at large populations. Fixed allocation, limited finance, accumulated provider receipts, finite external reserves, no service restart lending, hard thresholds, and versioned fixture duplication remain. Seeds vary multiple factors together; further one-factor analysis would be needed to isolate causes. No code changes to verified ORDE0005 during E06.

### Owner decision gate — STOP

Recommended next bounded tranche, subject to explicit approval: economic robustness and observability (one-factor causal sensitivity; fair allocation policy comparison; closed provider expenditure loops and explicit service restart rules only if approved; reduce versioned duplication without altering legacy fixtures). Alternative: C07–C08 playable low-poly milk errand integrating one authoritative economy and evidence-backed media, without expanding simulation domains. A third option is pause. No further campaign started. Final setting, currency, camera, renderer, roster, license and release remain reserved. Human review of these findings and choice of next tranche required; manual gameplay QA is not yet possible.
