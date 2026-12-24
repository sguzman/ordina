#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
rustc --version
cargo --version
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
bin=target/debug/ordina
"$bin" run 42 1000 --save "$tmp/full" > "$tmp/full.txt"
"$bin" run 42 321 --save "$tmp/part"
"$bin" resume "$tmp/part" 679 --save "$tmp/resumed" > "$tmp/resumed.txt"
cmp "$tmp/full" "$tmp/resumed"
cmp "$tmp/full.txt" "$tmp/resumed.txt"
"$bin" resume "$tmp/resumed" 0 --save "$tmp/resumed" > "$tmp/overwrite.txt"
cmp "$tmp/full" "$tmp/resumed"
cmp "$tmp/full.txt" "$tmp/overwrite.txt"
printf invalid > "$tmp/bad"
if "$bin" resume "$tmp/bad" 1 --save "$tmp/full"; then exit 1; fi
cmp "$tmp/full" "$tmp/resumed"
if "$bin" run 42 1 --bogus "$tmp/full"; then exit 1; fi
cmp "$tmp/full" "$tmp/resumed"
cat "$tmp/full.txt"
echo 'C01 CLI save/resume and rejection checks passed'
"$bin" economy-new 42 --save "$tmp/e0"
"$bin" economy-buy "$tmp/e0" 1 1 5 --save "$tmp/e1"
"$bin" economy-buy "$tmp/e1" 1 1 5 --save "$tmp/retry" | tee "$tmp/retry.txt"
grep -q '^outcome=Replayed' "$tmp/retry.txt"
cmp "$tmp/e1" "$tmp/retry"
"$bin" economy-buy "$tmp/e1" 2 2 5 --save "$tmp/e2" | tee "$tmp/e2.txt"
grep -qx 'tick=0 resident_cash=85 shop_cash=65 resident_milk=3 shop_milk=7 transactions=2' "$tmp/e2.txt"
"$bin" economy-buy "$tmp/e0" 1 1 5 --save "$tmp/alternate"
"$bin" economy-buy "$tmp/alternate" 2 2 5 --save "$tmp/alternate"
cmp "$tmp/e2" "$tmp/alternate"
for args in '1 2 5' '3 1 999' '3 99 1'; do
  if "$bin" economy-buy "$tmp/e2" $args --save "$tmp/e2"; then exit 1; fi
  cmp "$tmp/e2" "$tmp/alternate"
done
echo 'C02 CLI transaction replay and rejection checks passed'
"$bin" milk-scenario normal | tee "$tmp/normal.txt"
grep -qx 'scenario=normal tick=12 stock=5 quote=5' "$tmp/normal.txt"
"$bin" milk-scenario shock | tee "$tmp/shock.txt"
grep -qx 'scenario=shock tick=12 stock=0 quote=10' "$tmp/shock.txt"
grep -qx 'recovery tick=20 stock=5 quote=5' "$tmp/shock.txt"
echo 'C03 CLI matched supply and recovery scenarios passed'
"$bin" hamlet-scenario normal 5 | tee "$tmp/hamlet-normal.txt"
"$bin" hamlet-scenario shock 5 | tee "$tmp/hamlet-shock.txt"
grep -q '^day=1 consumed=3 .*balanced=true$' "$tmp/hamlet-normal.txt"
grep -q '^day=1 consumed=1 .*balanced=true$' "$tmp/hamlet-shock.txt"
grep -q '^player_cash=100 player_stock=0 ' "$tmp/hamlet-normal.txt"
grep -q '^player_cash=100 player_stock=0 ' "$tmp/hamlet-shock.txt"
echo 'C04 autonomous hamlet CLI checks passed'
"$bin" news-scenario normal 12 | tee "$tmp/news-normal"
"$bin" news-scenario shock 12 | tee "$tmp/news-shock"
grep -q 'milk out of stock at observation' "$tmp/news-shock"
if grep -q 'milk out of stock at observation' "$tmp/news-normal"; then exit 1; fi
grep -q 'wholesale milk quote 6; lead time for new orders 20 hours' "$tmp/news-shock"
if grep -Eq 'AccountId|CommandId|receipt|DEBUG ONLY|announced arrival' "$tmp/news-shock"; then exit 1; fi
"$bin" news-scenario shock 24 | tee "$tmp/news-recovery"
grep -q 'announced arrival of 5 units' "$tmp/news-recovery"
"$bin" news-scenario shock 24 > "$tmp/news-repeat"
cmp "$tmp/news-recovery" "$tmp/news-repeat"
echo 'C05 public news evidence and deterministic output checks passed'
for seed in 0 7 42; do
  for mode in normal shock; do
    "$bin" integrated-review "$seed" "$mode" --save-checkpoint "$tmp/review-checkpoint" | tee "$tmp/review-$seed-$mode"
    "$bin" integrated-review "$seed" "$mode" --save-checkpoint "$tmp/review-repeat-checkpoint" > "$tmp/review-repeat"
    cmp "$tmp/review-checkpoint" "$tmp/review-repeat-checkpoint"
    cmp "$tmp/review-$seed-$mode" "$tmp/review-repeat"
    grep -q '^attempt=closed tick=0 outcome=Closed ' "$tmp/review-$seed-$mode"
    grep -q '^attempt=cash tick=12 outcome=Transaction(InsufficientFunds) ' "$tmp/review-$seed-$mode"
    grep -q '^attempt=recovered tick=32 outcome=Purchased ' "$tmp/review-$seed-$mode"
    grep -q '^final tick=120 .*balanced=true replay_equal=true$' "$tmp/review-$seed-$mode"
  done
  grep -q '^attempt=noon tick=12 outcome=Purchased ' "$tmp/review-$seed-normal"
  grep -q '^attempt=noon tick=12 outcome=Transaction(InsufficientStock) ' "$tmp/review-$seed-shock"
  grep -q '^debug_delivery=.* tick=5 ' "$tmp/review-$seed-normal"
  grep -q '^debug_delivery=.* tick=21 ' "$tmp/review-$seed-shock"
done
echo 'C06 integrated multi-seed replay and recovery checks passed'
echo 'C06 bounded 365-day debug executable timing (includes replay, output redirected):'
time "$bin" hamlet-scenario normal 365 > "$tmp/long-review"
tail -n 2 "$tmp/long-review"
grep -q '^day=365 .*balanced=true$' "$tmp/long-review"
echo 'C06 long-horizon smoke passed'
"$bin" circulation-scenario normal 90 | tee "$tmp/circulation-normal"
"$bin" circulation-scenario shock 90 | tee "$tmp/circulation-shock"
"$bin" circulation-scenario shock 90 > "$tmp/circulation-repeat"
cmp "$tmp/circulation-shock" "$tmp/circulation-repeat"
grep -q '^day=90 milk=90 bread=90 unmet_milk=0 unmet_bread=0 paid_shifts=90 missed_wages=0 idle_days=0 ' "$tmp/circulation-normal"
grep -q '^day=60 milk=0 bread=0 unmet_milk=90 unmet_bread=90 paid_shifts=0 missed_wages=0 idle_days=30 ' "$tmp/circulation-shock"
grep -q '^day=90 milk=90 bread=90 unmet_milk=0 unmet_bread=0 paid_shifts=90 missed_wages=0 idle_days=0 ' "$tmp/circulation-shock"
echo 'E01 renewable circulation and matched interruption checks passed'
"$bin" labor-scenario normal 90 | tee "$tmp/labor-normal"
"$bin" labor-scenario shock 90 | tee "$tmp/labor-shock"
"$bin" labor-scenario shock 90 > "$tmp/labor-repeat"
cmp "$tmp/labor-shock" "$tmp/labor-repeat"
grep -q '^day=90 producer_shifts=60 service_shifts=30 jobless=0 ' "$tmp/labor-normal"
grep -Eq '^day=60 producer_shifts=[0-9]+ service_shifts=[0-9]+ jobless=[1-9][0-9]* ' "$tmp/labor-shock"
grep -q '^final days=90 .*replay_equal=true$' "$tmp/labor-shock"
echo 'E02 competing employment and cost shock checks passed'
"$bin" household-scenario normal 90 | tee "$tmp/household-normal"
"$bin" household-scenario shock 90 | tee "$tmp/household-shock"
"$bin" household-scenario shock 90 > "$tmp/household-repeat"
cmp "$tmp/household-shock" "$tmp/household-repeat"
"$bin" household-scenario player 1 | tee "$tmp/household-player"
grep -q '^day=1 jobless=.*player_cash=82 player_milk=3 balanced=true$' "$tmp/household-player"
grep -q '^day=90 jobless=.*balanced=true$' "$tmp/household-normal"
grep -q '^day=90 jobless=.*balanced=true$' "$tmp/household-shock"
echo 'E03 heterogeneous household budgets, obligations and player checks passed'
for mode in normal credit constrained; do
  "$bin" credit-scenario "$mode" 90 | tee "$tmp/credit-$mode"
  grep -q '^day=90 .*balanced=true$' "$tmp/credit-$mode"
  grep -q '^credit_final days=90 .*replay_equal=true$' "$tmp/credit-$mode"
done
"$bin" credit-scenario credit 90 > "$tmp/credit-repeat"
cmp "$tmp/credit-credit" "$tmp/credit-repeat"
grep -q '^day=60 .*originated=240 ' "$tmp/credit-credit"
grep -q '^day=60 .*originated=0 ' "$tmp/credit-constrained"
echo 'E04 bounded credit, adaptive retail and replay checks passed'
for mode in normal supply demand credit-open credit-closed; do
  "$bin" regional-scenario "$mode" 90 | tee "$tmp/regional-$mode"
  grep -q '^regional day=90 .*balanced=true$' "$tmp/regional-$mode"
  grep -q '^regional_final days=90 .*replay_equal=true$' "$tmp/regional-$mode"
done
"$bin" regional-scenario supply 90 > "$tmp/regional-repeat"
cmp "$tmp/regional-supply" "$tmp/regional-repeat"
grep -q '^regional day=60 imports=360 ' "$tmp/regional-supply"
grep -q '^regional day=60 .*requested=\[90, 90, 180\] ' "$tmp/regional-demand"
grep -q '^regional day=60 .*credit=240 ' "$tmp/regional-credit-open"
grep -q '^regional day=60 .*credit=0 ' "$tmp/regional-credit-closed"
echo 'E05 regional boundaries and public evidence checks passed'
echo 'E06 full engineering ensemble timing (debug executable, includes checkpoint and full replay):'
TIMEFORMAT='E06_TIMING real=%R user=%U sys=%S'
time "$bin" economic-review > "$tmp/economic-review"
cat "$tmp/economic-review"
"$bin" economic-review > "$tmp/economic-repeat"
cmp "$tmp/economic-review" "$tmp/economic-repeat"
test "$(grep -c '^E06_ROW ' "$tmp/economic-review")" -eq 132
grep -q '^E06_COMPLETE cases=132 balanced=true replay_equal=true public_audit=true$' "$tmp/economic-review"
echo 'E06 ensemble accounting, public evidence and deterministic stdout checks passed'

# E07: deterministic private diagnostic evidence (not public media).
for attempt in 1 2; do
  cargo test --locked -p ordina-core diagnostics::tests::annual_reserve_comparison_and_reconciliation -- --nocapture > "$tmp/e07-raw-$attempt"
  grep '^E07_RESERVE=' "$tmp/e07-raw-$attempt" > "$tmp/e07-$attempt"
  test "$(wc -l < "$tmp/e07-$attempt")" -eq 2
done
cmp "$tmp/e07-1" "$tmp/e07-2"
cat "$tmp/e07-1"
echo 'E07 cash-flow diagnostics deterministic evidence passed'

# E08: matched policy evidence, repeated without changing legacy fixtures.
for attempt in 1 2; do
  cargo test --locked -p ordina-core recirculation_tests::matched_provider_expenditure -- --nocapture > "$tmp/e08-raw-$attempt"
  grep '^E08_ROW ' "$tmp/e08-raw-$attempt" > "$tmp/e08-$attempt"
  test "$(wc -l < "$tmp/e08-$attempt")" -eq 8
done
cmp "$tmp/e08-1" "$tmp/e08-2"
cat "$tmp/e08-1"
echo 'E08 matched recirculation evidence passed'

# E09: isolate phase ordering from rotation, compare deterministic evidence.
for attempt in 1 2; do
  cargo test --locked -p ordina-core allocation_tests::matched_allocation_evidence -- --nocapture > "$tmp/e09-raw-$attempt"
  grep '^E09_ROW ' "$tmp/e09-raw-$attempt" > "$tmp/e09-$attempt"
  test "$(wc -l < "$tmp/e09-$attempt")" -eq 24
done
cmp "$tmp/e09-1" "$tmp/e09-2"
cat "$tmp/e09-1"
echo 'E09 matched market allocation evidence passed'

# E10: controlled recovery financing evidence.
for attempt in 1 2; do
  cargo test --locked -p ordina-core recovery_tests::matched_recovery_evidence -- --nocapture > "$tmp/e10-raw-$attempt"
  grep '^E10_ROW ' "$tmp/e10-raw-$attempt" > "$tmp/e10-$attempt"
  test "$(wc -l < "$tmp/e10-$attempt")" -eq 32
done
cmp "$tmp/e10-1" "$tmp/e10-2"
cat "$tmp/e10-1"
echo 'E10 matched recovery evidence passed'

# E11: deterministic event-linked causal traces.
for attempt in 1 2; do
  cargo test --locked -p ordina-core causality::tests -- --nocapture --test-threads=1 > "$tmp/e11-raw-$attempt"
  # Independent test threads may print complete rows in different order.
  # Canonicalize only row order; preserve every byte within each trace.
  sed -n 's/^.*\(E11_TRACE .*\)$/\1/p' "$tmp/e11-raw-$attempt" | LC_ALL=C sort > "$tmp/e11-$attempt"
  test "$(wc -l < "$tmp/e11-$attempt")" -eq 4
done
cmp "$tmp/e11-1" "$tmp/e11-2"
cat "$tmp/e11-1"
echo 'E11 deterministic causal trace evidence passed'

# E12: complete policy-version compatibility and matched shock matrix.
for attempt in 1 2; do
  cargo test --locked -p ordina-core review::tests::integrated_policy_matrix -- --nocapture > "$tmp/e12-raw-$attempt"
  grep '^E12_ROW ' "$tmp/e12-raw-$attempt" > "$tmp/e12-$attempt"
  test "$(wc -l < "$tmp/e12-$attempt")" -eq 48
done
cmp "$tmp/e12-1" "$tmp/e12-2"
cat "$tmp/e12-1"
echo 'E12 integrated policy matrix passed'

# H01: seed-stable identities and unchanged economic trajectories.
for attempt in 1 2; do
  cargo test --locked -p ordina-core social::tests::matched_identity_evidence -- --nocapture > "$tmp/h01-raw-$attempt"
  grep '^H01_ROW ' "$tmp/h01-raw-$attempt" > "$tmp/h01-$attempt"
  test "$(wc -l < "$tmp/h01-$attempt")" -eq 12
done
cmp "$tmp/h01-1" "$tmp/h01-2"
cat "$tmp/h01-1"
echo 'H01 identity and economic transparency passed'

# H02: deterministic experiences, memory and psychological trajectories.
for attempt in 1 2; do
  cargo test --locked -p ordina-core social::experience_tests::matched_experience_evidence -- --nocapture > "$tmp/h02-raw-$attempt"
  grep '^H02_ROW ' "$tmp/h02-raw-$attempt" > "$tmp/h02-$attempt"
  test "$(wc -l < "$tmp/h02-$attempt")" -eq 24
done
cmp "$tmp/h02-1" "$tmp/h02-2"
cat "$tmp/h02-1"
echo 'H02 matched psychological trajectories passed'

# H03: finite daily schedules and preservation of H02 trajectories.
for attempt in 1 2; do
  cargo test --locked -p ordina-core social::routine_tests::matched_routine_evidence -- --nocapture > "$tmp/h03-raw-$attempt"
  grep '^H03_ROW ' "$tmp/h03-raw-$attempt" > "$tmp/h03-$attempt"
  test "$(wc -l < "$tmp/h03-$attempt")" -eq 24
done
cmp "$tmp/h03-1" "$tmp/h03-2"
cat "$tmp/h03-1"
echo 'H03 matched daily routines passed'

# H04: directed ties and bilateral time conservation.
for attempt in 1 2; do
  cargo test --locked -p ordina-core social::relationships::tests::matched_relationship_evidence -- --nocapture > "$tmp/h04-raw-$attempt"
  grep '^H04_ROW ' "$tmp/h04-raw-$attempt" > "$tmp/h04-$attempt"
  test "$(wc -l < "$tmp/h04-$attempt")" -eq 24
done
cmp "$tmp/h04-1" "$tmp/h04-2"
cat "$tmp/h04-1"
echo 'H04 matched relationships passed'

# H05: bounded belief provenance and unchanged prior trajectories.
for attempt in 1 2; do
  cargo test --locked -p ordina-core social::beliefs::tests::matched_belief_evidence -- --nocapture > "$tmp/h05-raw-$attempt"
  grep '^H05_ROW ' "$tmp/h05-raw-$attempt" > "$tmp/h05-$attempt"
  test "$(wc -l < "$tmp/h05-$attempt")" -eq 24
done
cmp "$tmp/h05-1" "$tmp/h05-2"
cat "$tmp/h05-1"
echo 'H05 matched beliefs passed'

# H06: voluntary support and exact prior-state equivalence.
for attempt in 1 2; do
  cargo test --locked -p ordina-core social::support::tests::matched_support_evidence -- --nocapture > "$tmp/h06-raw-$attempt"
  grep '^H06_ROW ' "$tmp/h06-raw-$attempt" > "$tmp/h06-$attempt"
  test "$(wc -l < "$tmp/h06-$attempt")" -eq 24
done
cmp "$tmp/h06-1" "$tmp/h06-2"
cat "$tmp/h06-1"
echo 'H06 matched support passed'

# H07: integrated cross-version social review.
for attempt in 1 2; do
  cargo test --locked -p ordina-core social::review::integrated_social_matrix -- --nocapture > "$tmp/h07-raw-$attempt"
  grep '^H07_ROW ' "$tmp/h07-raw-$attempt" > "$tmp/h07-$attempt"
  test "$(wc -l < "$tmp/h07-$attempt")" -eq 144
done
cmp "$tmp/h07-1" "$tmp/h07-2"
cat "$tmp/h07-1"
echo 'H07 integrated social matrix passed'

# P01: stable topology and exact social/economic transparency.
for attempt in 1 2; do
  cargo test --locked -p ordina-core physical::tests::matched_physical_evidence -- --nocapture > "$tmp/p01-raw-$attempt"
  grep '^P01_ROW ' "$tmp/p01-raw-$attempt" > "$tmp/p01-$attempt"
  test "$(wc -l < "$tmp/p01-$attempt")" -eq 24
done
cmp "$tmp/p01-1" "$tmp/p01-2"
cat "$tmp/p01-1"
echo 'P01 matched physical topology passed'

# P02: immutable title and ordinance eligibility.
for attempt in 1 2; do
  cargo test --locked -p ordina-core physical::zoning::tests::matched_zoning_evidence -- --nocapture > "$tmp/p02-raw-$attempt"
  grep '^P02_ROW ' "$tmp/p02-raw-$attempt" > "$tmp/p02-$attempt"
  test "$(wc -l < "$tmp/p02-$attempt")" -eq 24
done
cmp "$tmp/p02-1" "$tmp/p02-2"
cat "$tmp/p02-1"
echo 'P02 matched zoning passed'

# P03: fixed building geometry, occupancy and inert ports.
for attempt in 1 2; do
  cargo test --locked -p ordina-core physical::buildings::tests::matched_building_evidence -- --nocapture > "$tmp/p03-raw-$attempt"
  grep '^P03_ROW ' "$tmp/p03-raw-$attempt" > "$tmp/p03-$attempt"
  test "$(wc -l < "$tmp/p03-$attempt")" -eq 24
done
cmp "$tmp/p03-1" "$tmp/p03-2"
cat "$tmp/p03-1"
echo 'P03 matched buildings passed'

# P04: deterministic road geometry, travel times and exact prior-state preservation.
for attempt in 1 2; do
  cargo test --locked -p ordina-core physical::roads::tests::matched_road_evidence -- --nocapture > "$tmp/p04-raw-$attempt"
  grep '^P04_ROW ' "$tmp/p04-raw-$attempt" > "$tmp/p04-$attempt"
  test "$(wc -l < "$tmp/p04-$attempt")" -eq 24
done
cmp "$tmp/p04-1" "$tmp/p04-2"
cat "$tmp/p04-1"
echo 'P04 matched roads passed'

# P05: deterministic deterioration and explicit damage provenance.
for attempt in 1 2; do
  cargo test --locked -p ordina-core physical::damage::tests::matched_condition_evidence -- --nocapture > "$tmp/p05-raw-$attempt"
  grep '^P05_ROW ' "$tmp/p05-raw-$attempt" > "$tmp/p05-$attempt"
  test "$(wc -l < "$tmp/p05-$attempt")" -eq 24
done
cmp "$tmp/p05-1" "$tmp/p05-2"
cat "$tmp/p05-1"
echo 'P05 matched condition passed'

# P06: finite repair labor, travel and material conservation.
for attempt in 1 2; do
  cargo test --locked -p ordina-core physical::repairs::tests::matched_repair_evidence -- --nocapture > "$tmp/p06-raw-$attempt"
  grep '^P06_ROW ' "$tmp/p06-raw-$attempt" > "$tmp/p06-$attempt"
  test "$(wc -l < "$tmp/p06-$attempt")" -eq 24
done
cmp "$tmp/p06-1" "$tmp/p06-2"
cat "$tmp/p06-1"
echo 'P06 matched repair passed'

# P07: integrated physical review and owner stop gate.
for attempt in 1 2; do
  cargo test --locked -p ordina-core physical::review::integrated_physical_matrix -- --nocapture > "$tmp/p07-raw-$attempt"
  grep '^P07_ROW ' "$tmp/p07-raw-$attempt" > "$tmp/p07-$attempt"
  test "$(wc -l < "$tmp/p07-$attempt")" -eq 48
done
cmp "$tmp/p07-1" "$tmp/p07-2"
cat "$tmp/p07-1"
echo 'P07 integrated physical review passed'

# EL01: electrical inventory, physical bindings and canonical replay.
for attempt in 1 2; do
  cargo test --locked -p ordina-core electrical::evidence::matched_topology_evidence -- --nocapture > "$tmp/el01-raw-$attempt"
  grep '^EL01_ROW ' "$tmp/el01-raw-$attempt" > "$tmp/el01-$attempt"
  test "$(wc -l < "$tmp/el01-$attempt")" -eq 24
done
cmp "$tmp/el01-1" "$tmp/el01-2"
cat "$tmp/el01-1"
echo 'EL01 matched electrical topology passed'

# EL02: finite generation, imports and storage energy balance.
for attempt in 1 2; do
  cargo test --locked -p ordina-core electrical::dispatch::tests::matched_dispatch_evidence -- --nocapture > "$tmp/el02-raw-$attempt"
  grep '^EL02_ROW ' "$tmp/el02-raw-$attempt" > "$tmp/el02-$attempt"
  test "$(wc -l < "$tmp/el02-$attempt")" -eq 24
done
cmp "$tmp/el02-1" "$tmp/el02-2"
cat "$tmp/el02-1"
echo 'EL02 matched energy dispatch passed'

# EL03: radial distribution and energy conservation.
for attempt in 1 2; do
  cargo test --locked -p ordina-core electrical::flow::tests::matched_flow_evidence -- --nocapture > "$tmp/el03-raw-$attempt"
  grep '^EL03_ROW ' "$tmp/el03-raw-$attempt" > "$tmp/el03-$attempt"
  test "$(wc -l < "$tmp/el03-$attempt")" -eq 24
done
cmp "$tmp/el03-1" "$tmp/el03-2"
cat "$tmp/el03-1"
echo 'EL03 matched radial flow passed'

# EL04: protection, outage and restoration replay.
for attempt in 1 2; do
  cargo test --locked -p ordina-core electrical::protection::tests::matched_outage_evidence -- --nocapture > "$tmp/el04-raw-$attempt"
  grep '^EL04_ROW ' "$tmp/el04-raw-$attempt" > "$tmp/el04-$attempt"
  test "$(wc -l < "$tmp/el04-$attempt")" -eq 24
done
cmp "$tmp/el04-1" "$tmp/el04-2"
cat "$tmp/el04-1"
echo 'EL04 protection passed'

# EL05: building service and finite load allocation.
for attempt in 1 2; do
  cargo test --locked -p ordina-core electrical::service::tests::matched_service_evidence -- --nocapture > "$tmp/el05-raw-$attempt"
  grep '^EL05_ROW ' "$tmp/el05-raw-$attempt" > "$tmp/el05-$attempt"
  test "$(wc -l < "$tmp/el05-$attempt")" -eq 24
done
cmp "$tmp/el05-1" "$tmp/el05-2"
cat "$tmp/el05-1"
echo 'EL05 building service passed'

# EL06: finite qualified electrical maintenance.
for attempt in 1 2; do
  cargo test --locked -p ordina-core electrical::maintenance::tests::matched_maintenance_evidence -- --nocapture > "$tmp/el06-raw-$attempt"
  grep '^EL06_ROW ' "$tmp/el06-raw-$attempt" > "$tmp/el06-$attempt"
  test "$(wc -l < "$tmp/el06-$attempt")" -eq 24
done
cmp "$tmp/el06-1" "$tmp/el06-2"
cat "$tmp/el06-1"
echo 'EL06 maintenance passed'

# EL07: metered tariffs, priority and cash settlement.
for attempt in 1 2; do
  cargo test --locked -p ordina-core electrical::tariff::tests::matched_tariff_evidence -- --nocapture > "$tmp/el07-raw-$attempt"
  grep '^EL07_ROW ' "$tmp/el07-raw-$attempt" > "$tmp/el07-$attempt"
  test "$(wc -l < "$tmp/el07-$attempt")" -eq 24
done
cmp "$tmp/el07-1" "$tmp/el07-2"
cat "$tmp/el07-1"
echo 'EL07 tariff and service policy passed'

# EL08 integrated electrical review.
cargo test --locked -p ordina-core electrical::review::integrated_electrical_matrix -- --nocapture --test-threads=1 > "$tmp/el08-raw"
sed -n 's/.*\(EL08_ROW .*\)/\1/p' "$tmp/el08-raw" > "$tmp/el08-rows"
test "$(wc -l < "$tmp/el08-rows")" -eq 60
cat "$tmp/el08-rows"
echo 'EL08 integrated electrical review passed'

# WA01: water inventory, physical bindings and canonical replay.
for attempt in 1 2; do
  cargo test --locked -p ordina-core water::tests::matched_water_topology_evidence -- --nocapture > "$tmp/wa01-raw-$attempt"
  sed -n 's/.*\(WA01_ROW .*\)/\1/p' "$tmp/wa01-raw-$attempt" > "$tmp/wa01-$attempt"
  test "$(wc -l < "$tmp/wa01-$attempt")" -eq 20
done
cmp "$tmp/wa01-1" "$tmp/wa01-2"
cat "$tmp/wa01-1"
echo 'WA01 water topology passed'

# WA02: finite water supply, treatment and storage.
for attempt in 1 2; do
  cargo test --locked -p ordina-core water::supply::tests::matched_supply_evidence -- --nocapture > "$tmp/wa02-raw-$attempt"
  sed -n 's/.*\(WA02_ROW .*\)/\1/p' "$tmp/wa02-raw-$attempt" > "$tmp/wa02-$attempt"
  test "$(wc -l < "$tmp/wa02-$attempt")" -eq 24
done
cmp "$tmp/wa02-1" "$tmp/wa02-2"
cat "$tmp/wa02-1"
echo 'WA02 water supply passed'

# WA03: bounded distribution, pressure, leaks and isolation.
for attempt in 1 2; do
  cargo test --locked -p ordina-core water::distribution::tests::matched_distribution_evidence -- --nocapture > "$tmp/wa03-raw-$attempt"
  sed -n 's/.*\(WA03_ROW .*\)/\1/p' "$tmp/wa03-raw-$attempt" > "$tmp/wa03-$attempt"
  test "$(wc -l < "$tmp/wa03-$attempt")" -eq 24
done
cmp "$tmp/wa03-1" "$tmp/wa03-2"
cat "$tmp/wa03-1"
echo 'WA03 distribution passed'

# WA04: electrical pump coupling and blackout recovery.
for attempt in 1 2; do
  cargo test --locked -p ordina-core water::coupling::tests::matched_pump_evidence -- --nocapture > "$tmp/wa04-raw-$attempt"
  sed -n 's/.*\(WA04_ROW .*\)/\1/p' "$tmp/wa04-raw-$attempt" > "$tmp/wa04-$attempt"
  test "$(wc -l < "$tmp/wa04-$attempt")" -eq 24
done
cmp "$tmp/wa04-1" "$tmp/wa04-2"
cat "$tmp/wa04-1"
echo 'WA04 pump coupling passed'

# WA05: indoor storage, fixture use and wastewater return.
for attempt in 1 2; do
  cargo test --locked -p ordina-core water::plumbing::tests::matched_plumbing_evidence -- --nocapture > "$tmp/wa05-raw-$attempt"
  sed -n 's/.*\(WA05_ROW .*\)/\1/p' "$tmp/wa05-raw-$attempt" > "$tmp/wa05-$attempt"
  test "$(wc -l < "$tmp/wa05-$attempt")" -eq 36
done
cmp "$tmp/wa05-1" "$tmp/wa05-2"
cat "$tmp/wa05-1"
echo 'WA05 building plumbing passed'

# WA06: sewer, drainage and storm runoff.
for attempt in 1 2; do
  cargo test --locked -p ordina-core water::sewer::tests::matched_sewer_evidence -- --nocapture > "$tmp/wa06-raw-$attempt"
  sed -n 's/.*\(WA06_ROW .*\)/\1/p' "$tmp/wa06-raw-$attempt" > "$tmp/wa06-$attempt"
  test "$(wc -l < "$tmp/wa06-$attempt")" -eq 18
done
cmp "$tmp/wa06-1" "$tmp/wa06-2"
cat "$tmp/wa06-1"
echo 'WA06 sewer and drainage passed'

# WA07: water maintenance and service policy.
for attempt in 1 2; do
  cargo test --locked -p ordina-core water::maintenance::tests::matched_maintenance_evidence -- --nocapture > "$tmp/wa07-raw-$attempt"
  sed -n 's/.*\(WA07_ROW .*\)/\1/p' "$tmp/wa07-raw-$attempt" > "$tmp/wa07-$attempt"
  test "$(wc -l < "$tmp/wa07-$attempt")" -eq 6
done
cmp "$tmp/wa07-1" "$tmp/wa07-2"
cat "$tmp/wa07-1"
echo 'WA07 maintenance and billing passed'

# WA08: full integrated water review.
cargo test --locked -p ordina-core water::review::integrated_water_matrix -- --ignored --nocapture --test-threads=1 > "$tmp/wa08-raw"
sed -n 's/.*\(WA08_ROW .*\)/\1/p' "$tmp/wa08-raw" > "$tmp/wa08-rows"
test "$(wc -l < "$tmp/wa08-rows")" -eq 60
cat "$tmp/wa08-rows"
echo 'WA08 integrated water review passed'

# CJ01: civic incident candidates and property authorization.
for attempt in 1 2; do
  cargo test --locked -p ordina-core justice::tests::matched_incident_evidence -- --nocapture > "$tmp/cj01-raw-$attempt"
  sed -n 's/.*\(CJ01_ROW .*\)/\1/p' "$tmp/cj01-raw-$attempt" > "$tmp/cj01-$attempt"
  test "$(wc -l < "$tmp/cj01-$attempt")" -eq 30
done
cmp "$tmp/cj01-1" "$tmp/cj01-2"
cat "$tmp/cj01-1"
echo 'CJ01 incident register passed'

# CJ02: explicit witness sources and reviewed documents.
for attempt in 1 2; do
  cargo test --locked -p ordina-core justice::evidence::tests::matched_evidence -- --nocapture > "$tmp/cj02-raw-$attempt"
  sed -n 's/.*\(CJ02_ROW .*\)/\1/p' "$tmp/cj02-raw-$attempt" > "$tmp/cj02-$attempt"
  test "$(wc -l < "$tmp/cj02-$attempt")" -eq 18
done
cmp "$tmp/cj02-1" "$tmp/cj02-2"
cat "$tmp/cj02-1"
echo 'CJ02 evidence passed'

# CJ03: voluntary reports, duplicate attachment and case lifecycle.
for attempt in 1 2; do
  cargo test --locked -p ordina-core justice::reporting::tests::matched_cases -- --nocapture > "$tmp/cj03-raw-$attempt"
  sed -n 's/.*\(CJ03_ROW .*\)/\1/p' "$tmp/cj03-raw-$attempt" > "$tmp/cj03-$attempt"
  test "$(wc -l < "$tmp/cj03-$attempt")" -eq 12
done
cmp "$tmp/cj03-1" "$tmp/cj03-2"
cat "$tmp/cj03-1"
echo 'CJ03 reporting passed'

# CJ04: bounded administrative review workload.
for attempt in 1 2; do
  cargo test --locked -p ordina-core justice::workload::tests::matched_workload -- --nocapture > "$tmp/cj04-raw-$attempt"
  sed -n 's/.*\(CJ04_ROW .*\)/\1/p' "$tmp/cj04-raw-$attempt" > "$tmp/cj04-$attempt"
  test "$(wc -l < "$tmp/cj04-$attempt")" -eq 12
done
cmp "$tmp/cj04-1" "$tmp/cj04-2"
cat "$tmp/cj04-1"
echo 'CJ04 workload passed'

# CJ05: due process and appeal replay.
cargo test --locked -p ordina-core justice::process::tests -- --nocapture

# CJ08: integrated civic review.
for attempt in 1 2; do
  cargo test --locked -p ordina-core justice::review::integrated_civic_matrix -- --nocapture --test-threads=1 > "$tmp/cj08-raw-$attempt"
  sed -n 's/.*\(CJ08_ROW .*\)/\1/p' "$tmp/cj08-raw-$attempt" > "$tmp/cj08-$attempt"
  test "$(wc -l < "$tmp/cj08-$attempt")" -eq 5
done
cmp "$tmp/cj08-1" "$tmp/cj08-2"
cat "$tmp/cj08-1"
echo 'CJ08 integrated civic review passed'
