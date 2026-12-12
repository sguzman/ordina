# E03 — household budgets and essential needs

ORDE0003 successor of E02, preserving exact Labor/E01/C-series fixtures. Same single Economy authority, labor offers, wage settlement, bounded input/import/production/export and service expiry. New landlord (6) and utility (7) cash accounts start at zero; no economic spending by these counterparties yet. Households are synthetic profiles, not demographic claims.

| Household | Opening cash | Weekly rent | Weekly utilities | Discretionary cash reserve | Food order |
|---|---:|---:|---:|---:|---|
| 10 | 8 | 7 | 3 | 0 | milk then bread |
| 11 | 40 | 14 | 4 | 5 | bread then milk |
| 12 | 100 | 21 | 5 | 20 | milk then bread |

Daily retail phase after earned wages: queued player food order attempted once before NPCs; then in ID order each household tries two preferred food servings, at milk6/bread5. If a preferred purchase fails, try alternate food (simplified serving substitution, not nutrition equivalence). Actual inventory consumption by commodity, unmet by preferred serving if both attempts fail, substitution logged separately. No food substitutes for housing/utilities. Every seventh day accrue rent/utility obligations once; after food, pay as much as possible rent first then utilities, outstanding arrears persist and retry every day. No interest, eviction, utility shutoff or forgiveness. Optional service at2 only if no bill arrears and remaining cash meets reserve. Unmet service means not purchased, not essential deprivation. Fixed ID ordering biases allocation, explicitly provisional. Reserves are cash thresholds rather than separate accounts. Player idle unless explicit next-day order for 1..3 units milk/bread; purchase through same retail ledger, stock retained by player, no player employment or bills yet. Duplicate pending request rejected atomically; business refusal recorded on attempt. No graphical interface.

Accounting extends E02: each household opening cash + actual wage income = closing cash + food/service outlays + paid bills. Every bill due = paid + arrears by household/type; provider cash equals receipts. Food servings + unmet = two per household-day. Physical totals include retained player stock, no hidden subsidies. Wages reconciled independently. ORDE0003 uses same 72-byte header with canonical 24-byte input records (tag, value, extra); pending player order reconstructed, earlier formats rejected by this successor but prior fixtures remain usable. No checksum/migration. Maximum365 days.

Matched normal vs input price8 days31–60, price1 thereafter. Hypotheses: differentiated cash/arrears and consumption, reduced earned income and food access during producer stress; not guaranteed recovery. Player case queues three milk on day1 to test stock competition and substitution. No claims before CI. Weekly charges and prices synthetic, providers accumulate cash without recycling (long-run leakage to investigate in E06), fixed wage and immediate matching inherited. No lending until E04.

```sh
nix develop --command cargo run --locked -p ordina-cli -- household-scenario normal 90
nix develop --command cargo run --locked -p ordina-cli -- household-scenario shock 90
nix develop --command cargo run --locked -p ordina-cli -- household-scenario player 1
nix develop --command bash scripts/check.sh
```

## Measured evidence
[CI 49026010682](https://github.com/sguzman/ordina/actions/runs/49026010682) passed both toolchains after candidate formatting. Host output (includes preceding labor fixture results):

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 35 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
final days=90 stats=Stats { imported: 1080, input_used: 1080, produced: [540, 540, 540], consumed: [270, 270, 270], unmet: [0, 0, 0], exported: [270, 270, 270], expired: 0, shifts: [180, 90], jobless_days: 0, hires: 3, layoffs: 0, switches: 0, vacancies: 90, wage_due: 4140, wage_paid: 4140, missed_payments: 0, firm_revenue: [4860, 1890], operating_cost: [1080, 180] } jobs=[Some(AccountId(3)), Some(AccountId(3)), Some(AccountId(5))] events=3963 transactions=1710 cash_total=20436 replay_equal=true
final days=90 stats=Stats { imported: 774, input_used: 774, produced: [387, 387, 702], consumed: [198, 198, 270], unmet: [72, 72, 0], exported: [189, 189, 351], expired: 81, shifts: [129, 117], jobless_days: 24, hires: 4, layoffs: 1, switches: 2, vacancies: 63, wage_due: 3702, wage_paid: 3702, missed_payments: 0, firm_revenue: [3492, 2295], operating_cost: [1194, 234] } jobs=[Some(AccountId(3)), Some(AccountId(3)), Some(AccountId(5))] events=3696 transactions=1416 cash_total=20436 replay_equal=true
day=30 household=10 cash=58 income=480 food=60 unmet_food=0 substitutions=0 services=30 bills_due=[28, 12] bills_paid=[28, 12] arrears=[0, 0]
day=30 household=11 cash=58 income=480 food=60 unmet_food=0 substitutions=0 services=30 bills_due=[56, 16] bills_paid=[56, 16] arrears=[0, 0]
day=30 household=12 cash=26 income=420 food=60 unmet_food=0 substitutions=0 services=30 bills_due=[84, 20] bills_paid=[84, 20] arrears=[0, 0]
day=30 jobless=0 producer_cash=400 player_cash=100 player_milk=0 balanced=true
day=60 household=10 cash=108 income=960 food=120 unmet_food=0 substitutions=0 services=60 bills_due=[56, 24] bills_paid=[56, 24] arrears=[0, 0]
day=60 household=11 cash=76 income=960 food=120 unmet_food=0 substitutions=0 services=60 bills_due=[112, 32] bills_paid=[112, 32] arrears=[0, 0]
day=60 household=12 cash=0 income=840 food=120 unmet_food=0 substitutions=0 services=36 bills_due=[168, 40] bills_paid=[168, 40] arrears=[0, 0]
day=60 jobless=0 producer_cash=700 player_cash=100 player_milk=0 balanced=true
day=90 household=10 cash=158 income=1440 food=180 unmet_food=0 substitutions=0 services=90 bills_due=[84, 36] bills_paid=[84, 36] arrears=[0, 0]
day=90 household=11 cash=94 income=1440 food=180 unmet_food=0 substitutions=0 services=90 bills_due=[168, 48] bills_paid=[168, 48] arrears=[0, 0]
day=90 household=12 cash=0 income=1260 food=180 unmet_food=0 substitutions=0 services=36 bills_due=[252, 60] bills_paid=[252, 46] arrears=[0, 14]
day=90 jobless=0 producer_cash=1000 player_cash=100 player_milk=0 balanced=true
final days=90 stats=Stats { imported: 1080, input_used: 1080, produced: [540, 540, 540], consumed: [270, 270, 216], unmet: [0, 0, 54], exported: [270, 270, 324], expired: 0, shifts: [180, 90], jobless_days: 0, hires: 3, layoffs: 0, switches: 0, vacancies: 90, wage_due: 4140, wage_paid: 4140, missed_payments: 0, firm_revenue: [4860, 2052], operating_cost: [1080, 180] } cash_total=20548 events=4129 replay_equal=true
day=30 household=10 cash=58 income=480 food=60 unmet_food=0 substitutions=0 services=30 bills_due=[28, 12] bills_paid=[28, 12] arrears=[0, 0]
day=30 household=11 cash=58 income=480 food=60 unmet_food=0 substitutions=0 services=30 bills_due=[56, 16] bills_paid=[56, 16] arrears=[0, 0]
day=30 household=12 cash=26 income=420 food=60 unmet_food=0 substitutions=0 services=30 bills_due=[84, 20] bills_paid=[84, 20] arrears=[0, 0]
day=30 jobless=0 producer_cash=400 player_cash=100 player_milk=0 balanced=true
day=60 household=10 cash=0 income=576 food=72 unmet_food=48 substitutions=0 services=55 bills_due=[56, 24] bills_paid=[56, 22] arrears=[0, 2]
day=60 household=11 cash=288 income=908 food=72 unmet_food=48 substitutions=0 services=60 bills_due=[112, 32] bills_paid=[112, 32] arrears=[0, 0]
day=60 household=12 cash=220 income=840 food=72 unmet_food=48 substitutions=0 services=58 bills_due=[168, 40] bills_paid=[168, 40] arrears=[0, 0]
day=60 jobless=24 producer_cash=36 player_cash=100 player_milk=0 balanced=true
day=90 household=10 cash=50 income=1056 food=132 unmet_food=48 substitutions=0 services=84 bills_due=[84, 36] bills_paid=[84, 36] arrears=[0, 0]
day=90 household=11 cash=304 income=1386 food=132 unmet_food=48 substitutions=0 services=90 bills_due=[168, 48] bills_paid=[168, 48] arrears=[0, 0]
day=90 household=12 cash=146 income=1260 food=132 unmet_food=48 substitutions=0 services=88 bills_due=[252, 60] bills_paid=[252, 60] arrears=[0, 0]
day=90 jobless=24 producer_cash=334 player_cash=100 player_milk=0 balanced=true
final days=90 stats=Stats { imported: 774, input_used: 774, produced: [387, 387, 702], consumed: [198, 198, 262], unmet: [72, 72, 8], exported: [189, 189, 352], expired: 88, shifts: [129, 117], jobless_days: 24, hires: 4, layoffs: 1, switches: 2, vacancies: 63, wage_due: 3702, wage_paid: 3702, missed_payments: 0, firm_revenue: [3492, 2284], operating_cost: [1194, 234] } cash_total=20548 events=3900 replay_equal=true
day=1 household=10 cash=12 income=16 food=2 unmet_food=0 substitutions=1 services=1 bills_due=[0, 0] bills_paid=[0, 0] arrears=[0, 0]
day=1 household=11 cash=49 income=16 food=1 unmet_food=1 substitutions=0 services=1 bills_due=[0, 0] bills_paid=[0, 0] arrears=[0, 0]
day=1 household=12 cash=112 income=14 food=0 unmet_food=2 substitutions=0 services=1 bills_due=[0, 0] bills_paid=[0, 0] arrears=[0, 0]
day=1 jobless=0 producer_cash=110 player_cash=82 player_milk=3 balanced=true
final days=1 stats=Stats { imported: 12, input_used: 12, produced: [6, 6, 6], consumed: [0, 3, 3], unmet: [2, 1, 0], exported: [3, 3, 3], expired: 0, shifts: [2, 1], jobless_days: 0, hires: 3, layoffs: 0, switches: 0, vacancies: 1, wage_due: 46, wage_paid: 46, missed_payments: 0, firm_revenue: [54, 21], operating_cost: [12, 2] } cash_total=20548 events=52 replay_equal=true
E03 heterogeneous household budgets, obligations and player checks passed
```

Strict follow-up pending. All monetary and behavioral parameters are synthetic; no empirical claim. Household outcomes reflect the explicit allocation order, prices and bill rules.

Final strict [CI 49026574112](https://github.com/sguzman/ordina/actions/runs/49026574112) passed both toolchains without temporary formatting, all 35 unit tests and C01–C06/E01–E03 CLI checks. E03 complete; E04 next.
