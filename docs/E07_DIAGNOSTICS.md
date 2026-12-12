# E07 — cash-flow diagnostics

Implement read-only reconciliation of an ordered pair of RegionalEconomy checkpoints. A window requires event and receipt prefix equality, balanced endpoints, correspondence of every successful trade event with its committed journal receipt, and opening + inflow = closing + outflow for each of eleven accounts. Failed trades are counted separately by exact rejection and never included in financial flows. Aggregate receipt amounts by purpose; expose regional net cash movement and retained provider cash through account-level rows. Household food and jobless-day deltas are outcomes, not proof of causation. Public media remains unchanged: these diagnostics contain private/debug information.

Compare 365-day normal and low-reserve idle cases and a subwindow restored from a checkpoint. Check exact replay, inconsistent endpoints rejection, and failed trade exclusion. Current scope diagnoses rather than changes the economic model; E08 addresses circulation only after this gate.

Implementation candidate and strict verification pending.

## Verified evidence

Strict [CI 49033001337](https://github.com/sguzman/ordina/actions/runs/49033001337) at 412edc6dc2e060c20e1a2511266fcf55afc87ee4 passed 48 tests and all regressions in host and pinned Nix. Both diagnostic rows repeated exactly and matched across toolchains. [Evidence](E07_EVIDENCE.json) records all eleven balances and flows, trade purposes and rejection counts. Normal vs low reserves: food 2190/548, unmet 0/1642, jobless worker-days 0/840, committed 7142/1692, regional closing 9230/2, provider retained 2579/632. Low reserve has 3284 insufficient funds and 36 insufficient stock trade attempts; counts include retry/substitution attempts and are not unique affected people. Producer closes at 940 with household cash zero. No behavior changes; no causal attribution from balances alone. E07 complete.
