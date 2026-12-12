# C06 measured evidence — initial gate

Source: [CI 49019160947](https://github.com/sguzman/ordina/actions/runs/49019160947), commit cae435970d17fb237b42db9bd1b9cc543689f675, host and pinned Nix both passed after candidate formatting. All 23 unit tests passed. Six paired runs repeated with identical stdout and checkpoint bytes; each restored checkpoint and matched final state, exact snapshot and public reports. All six closed and cash attempts rejected, all normal noon attempts succeeded, all shock noon attempts rejected for insufficient stock, all hour-32 attempts succeeded. First deliveries hour 5 normal vs 21 shock. Noon normal stock 3/4/3 (seeds 0/7/42), quote 5; shock stock 0, quote 10, pending due 21. Final each normal consumed 15, player cash 90, player milk 2, shop stock 5, transactions 52, remaining milk 46; each shock consumed 13, cash 95, milk 1, shop stock 4, transactions 48, remaining milk 48. All final cash total 580, quote 5, snapshot 3080 bytes, balanced true. Events 89/87/89 for both modes. One-year idle normal smoke: 59 consumed, shop stock 2, quote 7, player cash 100 and milk 0, events 4452, transactions 192, balanced true. Debug executable wall time including replay and redirected output: host 24 ms, Nix 41 ms; single measurements, no performance guarantee. This is resource exhaustion, not sustainable economics.

## Host evidence excerpts

```text
review seed=0 mode=normal
attempt=closed tick=0 outcome=Closed evidence=4
checkpoint tick=12 stock=3 quote=5 pending=None
attempt=cash tick=12 outcome=Transaction(InsufficientFunds) evidence=17
attempt=noon tick=12 outcome=Purchased evidence=18
attempt=recovered tick=32 outcome=Purchased evidence=34
debug_delivery=6 tick=5 dependency_ids=[3, 5, 6]
final tick=120 consumed=15 player_cash=90 player_milk=2 stock=5 quote=5 events=89 transactions=52 cash_total=580 remaining_milk=46 snapshot_bytes=3080 balanced=true replay_equal=true
review seed=0 mode=shock
attempt=closed tick=0 outcome=Closed evidence=5
checkpoint tick=12 stock=0 quote=10 pending=Some(21)
attempt=cash tick=12 outcome=Transaction(InsufficientFunds) evidence=17
attempt=noon tick=12 outcome=Transaction(InsufficientStock) evidence=18
attempt=recovered tick=32 outcome=Purchased evidence=34
debug_delivery=24 tick=21 dependency_ids=[3, 6, 24]
final tick=120 consumed=13 player_cash=95 player_milk=1 stock=4 quote=5 events=89 transactions=48 cash_total=580 remaining_milk=48 snapshot_bytes=3080 balanced=true replay_equal=true
review seed=7 mode=normal
attempt=closed tick=0 outcome=Closed evidence=4
checkpoint tick=12 stock=4 quote=5 pending=None
attempt=cash tick=12 outcome=Transaction(InsufficientFunds) evidence=16
attempt=noon tick=12 outcome=Purchased evidence=17
attempt=recovered tick=32 outcome=Purchased evidence=34
debug_delivery=6 tick=5 dependency_ids=[3, 5, 6]
final tick=120 consumed=15 player_cash=90 player_milk=2 stock=5 quote=5 events=87 transactions=52 cash_total=580 remaining_milk=46 snapshot_bytes=3080 balanced=true replay_equal=true
review seed=7 mode=shock
attempt=closed tick=0 outcome=Closed evidence=5
checkpoint tick=12 stock=0 quote=10 pending=Some(21)
attempt=cash tick=12 outcome=Transaction(InsufficientFunds) evidence=16
attempt=noon tick=12 outcome=Transaction(InsufficientStock) evidence=17
attempt=recovered tick=32 outcome=Purchased evidence=34
debug_delivery=24 tick=21 dependency_ids=[3, 6, 24]
final tick=120 consumed=13 player_cash=95 player_milk=1 stock=4 quote=5 events=87 transactions=48 cash_total=580 remaining_milk=48 snapshot_bytes=3080 balanced=true replay_equal=true
review seed=42 mode=normal
attempt=closed tick=0 outcome=Closed evidence=4
checkpoint tick=12 stock=3 quote=5 pending=None
attempt=cash tick=12 outcome=Transaction(InsufficientFunds) evidence=17
attempt=noon tick=12 outcome=Purchased evidence=18
attempt=recovered tick=32 outcome=Purchased evidence=33
debug_delivery=6 tick=5 dependency_ids=[3, 5, 6]
final tick=120 consumed=15 player_cash=90 player_milk=2 stock=5 quote=5 events=89 transactions=52 cash_total=580 remaining_milk=46 snapshot_bytes=3080 balanced=true replay_equal=true
review seed=42 mode=shock
attempt=closed tick=0 outcome=Closed evidence=5
checkpoint tick=12 stock=0 quote=10 pending=Some(21)
attempt=cash tick=12 outcome=Transaction(InsufficientFunds) evidence=17
attempt=noon tick=12 outcome=Transaction(InsufficientStock) evidence=18
attempt=recovered tick=32 outcome=Purchased evidence=33
debug_delivery=24 tick=21 dependency_ids=[3, 6, 24]
final tick=120 consumed=13 player_cash=95 player_milk=1 stock=4 quote=5 events=89 transactions=48 cash_total=580 remaining_milk=48 snapshot_bytes=3080 balanced=true replay_equal=true
C06 integrated multi-seed replay and recovery checks passed
C06 bounded 365-day debug executable timing (includes replay, output redirected):
real	0m0.024s
day=365 consumed=59 shop_stock=2 quote=7 balanced=true
C06 long-horizon smoke passed
```

Final strict [CI 49019305216](https://github.com/sguzman/ordina/actions/runs/49019305216) passed both toolchains on 2a7c30c779a83402dbdfe872a090990911e80599 without temporary formatting. All initial gate assertions retained. The timings above remain the original measurements, not final-run timings.
