# C05 — public observation and media

Synthetic observation policy: regional market inputs are public bulletins (wholesale quote and lead time for NEW orders); shop price changes are posted quotes (not completed sales); shop publicly announces actual delivery quantity (no private receipt); explicit public shelf notice at genesis and on availability changes sampled after hourly phases and player purchases. No intra-hour availability guarantee; notices are historical observations, not current availability promises. Public facts are restricted typed projections; source events have stable IDs and observation ticks. No private balances, individual purchases/refusals, wages, orders, receipts or private causal links in public text. IDs refer to public source events; they are debugging metadata, not secret-free opaque identifiers for a network API. Outlet selection is deterministic: local radio shelf and arrival notices; market bulletin external and retail quotes. Publication tick is report query time; no retroactive knowledge beyond cutoff. Attribution is explicit to the synthetic announcement source; no rumor generation, editorial opinion or fact-checking model. These are deterministic text reports, not audio or real-world news.

Privileged inspect validates contiguous event IDs, monotone ticks and prior causal references, traverses unique ancestors in event order; not a complete causal proof. Only explicitly requested debug output contains private raw events. Read-only projections never change simulation state. Version ORDH0005 replays new public event history, rejects ORDH0004 rather than silently renumbering old events. C04 economic behavior unchanged; event counts increase. C01–C03 formats remain unchanged. No migration yet.

CLI:
```sh
nix develop --command cargo run --locked -p ordina-cli -- news-scenario shock 12
nix develop --command cargo run --locked -p ordina-cli -- news-scenario shock 24
# Optional privileged inspection: append --inspect EVENT_ID from public output
```
Tests: visibility allowlist, time cutoff, distinct outlets, normal vs shock, actual arrivals vs future schedule, backward refs, deterministic restore, version rejection. Initial CI pending; C06 consolidates review.

Initial CI 49017174275 failed a single privacy assertion on the ordinary word receipt in a delivery announcement. Public wording changed to arrival; no private data fields or checks relaxed. Corrected runtime and CLI verification pending.

Corrected [CI 49017425779](https://github.com/sguzman/ordina/actions/runs/49017425779) passed both toolchains, all 23 unit tests and public news CLI checks after candidate formatting. Strict formatting follow-up pending.

Final strict CI [49017837442](https://github.com/sguzman/ordina/actions/runs/49017837442) passed both toolchains without candidate formatting. C05 complete, 23 unit tests and all CLI regressions passed. No audio, editorial psychology or independent fact checking claimed.
