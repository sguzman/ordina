# C06 — initial integrated headless review

Scope: consolidate C01–C05; no new simulation domains. Paired seeds 0, 7, 42, each with same initial configuration. Default three autonomous households plus independent player. Only initial market intervention differs: normal wholesale 3/delay 4, shock 6/delay 20. Both reset to 3/4 at hour 12; pending orders retain original arrival and cost. Player attempts at hour 0 (closed), 12 (unaffordable large purchase then one unit), 32 (one unit after recovery). At hour 12 save ORDH0005, restore and continue, verify exact final snapshot, state and public observations; compare repeated CLI output and checkpoint bytes. Observe public evidence at noon and separately labeled debug delivery ancestry. Run to hour 120. Expected normal noon purchase succeeds, disrupted noon fails due to stock, both recover; first delivery at hours 5 vs 21. These are hypotheses until CI passes.

```sh
nix develop --command bash scripts/check.sh
nix develop --command cargo run --locked -p ordina-cli -- integrated-review 42 normal
nix develop --command cargo run --locked -p ordina-cli -- integrated-review 42 shock --save-checkpoint /tmp/ordina-review.save
```

Full suite additionally retains earlier idle, insufficient funds/stock, overflow, duplicate and private-data tests. Bounded 365-day debug CLI smoke measures wall time including replay and output redirected, not a throughput benchmark, frame budget or hardware guarantee. No empirical calibration or sustainable economy. Seed sensitivity only shifts schedules, not random behavior. No physical world or real audio. ORDH0004 rejected, no migration; ORDH0005 replay-only, no checksum, O(history). Public projections not an access-control sandbox. Fixed price/expense rules, finite employer/supplier, single commodity and shop, no production. Causal links partial, not causal proof. Review gate requires archived measured results and final strict CI before owner chooses next campaign. No C07+ implementation authorized.

Initial CI pending.

Initial gate passed [CI 49019160947](https://github.com/sguzman/ordina/actions/runs/49019160947). See [measured evidence](C06_EVIDENCE.md) for actual outcomes and performance caveats. Strict follow-up pending.

## Final gate and owner review

Strict [CI 49019305216](https://github.com/sguzman/ordina/actions/runs/49019305216) passed host and pinned Nix without candidate formatting. C00–C06 complete. The technical first-slice gate passes: distinct modeled milk outcomes, autonomous idle activity, finite accounting, reproducible persistence and evidence-backed observation. No playability, fun, realism, sustained economy or renderer performance claim. Existing docs/C06_EVIDENCE.md contains measured initial-gate evidence. Recommend evaluating a thin low-poly 3D client (C07) and then physical milk errand (C08), with no engine rewrite or premature asset production; alternatively deepen renewable economics first or park. These are choices, not approvals. Stop until owner authorizes next scope.
