# E01 — renewable economic circulation

Separate daily experimental fixture `Circulation` uses the same C02 Economy for all balances, transaction receipts and inventories. C01–C06 modules and saves remain unchanged. No geographic or currency commitment. Three assigned worker households IDs 10–12, producer 3, grocer 2, regional counterparty 4, idle player 1. All inventory starts zero. Default cash: region 10000, producer/shop 100 each, household 12 each, player 100. Regional money finite; never replenished invisibly.

Daily phases: (1) upstream source adds up to 12 raw units to regional warehouse cap 12; (2) producer buys up to 12 raw units at price 1 subject to stocks/cash; (3) at most six batches, each consumes 2 raw units and produces 1 milk plus 1 bread (abstract recipe units, not mass or agricultural realism), output inventory cap 12 each; (4) wholesale up to shop target 3 per good at 5, exports up to 3 per good at 4, cash changes through purchases and exported goods leave modeled inventory via named sink; (5) when any production occurs, fixed assigned work wage 12 attempted for each household in ID order, recorded failures; (6) each household attempts one milk and bread at 6 each, consumes if present, unmet counts separate. All transactions use existing checked authority. Inventory operations validate full recipe before mutation. No credit, hiring, physical transport or wage liabilities yet. Partial batch still triggers fixed wage schedule; an explicit provisional rule. No speculative cash or goods injected on distress.

Conservation: cash total = genesis; raw stock + used = imported; finished stock + consumed + exported = produced, for each good; raw used = sum of finished output in recipe units. Event journal records operation and outcome, no complete cause DAG or public news for new fixture yet. Input shortage can stop output and work; external region can run out of cash. Fixed prices and planned export purchases are synthetic boundary assumptions, not a market equilibrium. Normal daily expected net regional cash outflow 12; producer +6, shop +6, households unchanged. Finite boundary permits 90/365-day baseline with chosen reserves but is not indefinite sustainability. No seed-dependent behavior in E01; deterministic schedule, heterogeneous budgets configurable for later tests.

Version ORDE0001: header magic, six initial cash values (region, producer, shop, three households), input record count, 16-byte records (tag/value). Canonical day replay, capacity control 0..12, max 365 days; no checksum or migration. Events are reconstructed, not independently serialized. CLI outputs interval metrics plus cumulative summary and exact replay check.

```sh
nix develop --command cargo run --locked -p ordina-cli -- circulation-scenario normal 90
nix develop --command cargo run --locked -p ordina-cli -- circulation-scenario shock 90
nix develop --command bash scripts/check.sh
```

Matched interruption days 31–60 sets upstream capacity 0, restores 12 on day 61. Hypotheses: 90-day normal consumption 270 of each, paid shifts 270; shock 180 each and 180 paid shifts, 30 idle days; both late-window consumption 90 each. No automatic rescue. Finite regional and firm cash fixture tests missed wages, unmet demand, no money creation. Atomic recipe rejects overflow/insufficient inputs/duplicates without mutation; replay checked. Initial CI pending, outcomes not yet measured.

## Initial measured evidence
[CI 49022916228](https://github.com/sguzman/ordina/actions/runs/49022916228) passed both toolchains after candidate formatting. Host output:

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
day=30 milk=90 bread=90 unmet_milk=0 unmet_bread=0 paid_shifts=90 missed_wages=0 idle_days=0 export_revenue=720 wholesale_revenue=900 producer_cash=280 region_cash=9640 balanced=true
day=60 milk=90 bread=90 unmet_milk=0 unmet_bread=0 paid_shifts=90 missed_wages=0 idle_days=0 export_revenue=720 wholesale_revenue=900 producer_cash=460 region_cash=9280 balanced=true
day=90 milk=90 bread=90 unmet_milk=0 unmet_bread=0 paid_shifts=90 missed_wages=0 idle_days=0 export_revenue=720 wholesale_revenue=900 producer_cash=640 region_cash=8920 balanced=true
final days=90 stats=Stats { imported: 1080, input_used: 1080, produced: [540, 540], exported: [270, 270], consumed: [270, 270], unmet: [0, 0], paid_shifts: 270, missed_wages: 0, idle_days: 0, wholesale_revenue: 2700, export_revenue: 2160 } events=2160 transactions=1260 cash_total=10336 replay_equal=true
day=30 milk=90 bread=90 unmet_milk=0 unmet_bread=0 paid_shifts=90 missed_wages=0 idle_days=0 export_revenue=720 wholesale_revenue=900 producer_cash=280 region_cash=9640 balanced=true
day=60 milk=0 bread=0 unmet_milk=90 unmet_bread=90 paid_shifts=0 missed_wages=0 idle_days=30 export_revenue=0 wholesale_revenue=0 producer_cash=280 region_cash=9640 balanced=true
day=90 milk=90 bread=90 unmet_milk=0 unmet_bread=0 paid_shifts=90 missed_wages=0 idle_days=0 export_revenue=720 wholesale_revenue=900 producer_cash=460 region_cash=9280 balanced=true
final days=90 stats=Stats { imported: 720, input_used: 720, produced: [360, 360], exported: [180, 180], consumed: [180, 180], unmet: [90, 90], paid_shifts: 180, missed_wages: 0, idle_days: 30, wholesale_revenue: 1800, export_revenue: 1440 } events=1832 transactions=840 cash_total=10336 replay_equal=true
E01 renewable circulation and matched interruption checks passed
```

Strict follow-up pending. These are synthetic fixture results, not an empirically calibrated economy.

Final strict [CI 49023863196](https://github.com/sguzman/ordina/actions/runs/49023863196) passed both toolchains without temporary formatting, all 27 unit tests and previous CLI regressions. E01 complete. E02 next.
