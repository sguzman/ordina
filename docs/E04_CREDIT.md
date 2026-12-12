# E04 — bounded credit and adaptive retail

ORDE0004 CreditEconomy successor preserves earlier exact fixtures; one C02 Economy per simulation. E03 household, production, job, bill and wage rules retained. New lender ID8, default cash300. All credit transfers use the same cash ledger; no deposit creation or implicit capital. One lifetime producer working-capital loan of240, requested when current productive capacity cannot be fully funded after prior wage settlement and debt service; approval requires credit limit240, lender cash and no producer wage arrears. Denied decisions logged, no partial origination. Lender and borrower fixed identities. No household credit or refinancing. Limit0 holds identical lender reserves but prohibits origination for matched experiment.

Loan contractual charge24 (10% of principal, flat one-time, NOT annualized rate); first due seven days after draw. Weekly full installment of min(40, outstanding principal) plus all outstanding charge. Failed checked transfer leaves both claims unchanged; two consecutive missed installments mark default once. Default is a retained historical flag; collection continues on scheduled dates, no acceleration, writeoff, compounding or bankruptcy resolution. Successful installments reset consecutive misses and reduce claims exactly once. Prior earned wages retry before debt, then import, capacity/credit and labor allocation. Loan draw is not operating revenue; principal and charge repayment tracked separately. Producer net financial position is cash minus unpaid wages and contract principal/charge, excludes inventories, fixed assets and valuation; not a complete solvency measure.

Cash total invariant inherited; principal originated = outstanding + repaid, contractual charge accrued = outstanding + paid; no waiver/writeoff. Lender opening cash + paid principal + paid charge = closing cash + originated. E03 household, wage, bill and commodity invariants retained. Separate historical default from outstanding debt and present liquidity. Direct unit test exercises default and later recovery without erasing claim (synthetic cash transfers in that isolated fixture, not scenario).

Retail: before shopping, target = clamp(previous day's successful unit sales + one if prior affordable stock refusal,3,6); start prior sales3. Wholesale quote5 + min((input price-1)/3,2). Reorder constrained by actual inventory and cash. Posted retail quote = base (milk6, bread5) + wholesale premium + one for prior affordable stock refusal + one for stock below target after restock. Both player and NPCs use same authoritative quote. Reset daily sales/shortage after quote; stock failures due to buyers lacking cash do not count as affordable stockouts. Prices bounded, not equilibrium; this rule may produce oscillation or suppress consumption and must be evaluated, not claimed realistic. No market clearing auction or strategic bargaining.

90-day normal, credit-enabled cost shock and identical constrained shock (price8 days31–60, then1). Report cash, loan balance, defaults, wages, jobs, food, arrears, quote and stock; compare liquidity relief and adverse consequences. Actual evidence pending CI. Snapshot ORDE0004 88-byte header (adds lender balance and limit), 24-byte canonical inputs inherited; earlier fixtures unchanged. Provisional one-borrower model and repeated fixture code are intentional compatibility tradeoffs; consolidate common policy only with regression-preserving changes. No renderer.

```sh
nix develop --command cargo run --locked -p ordina-cli -- credit-scenario credit 90
nix develop --command cargo run --locked -p ordina-cli -- credit-scenario constrained 90
nix develop --command bash scripts/check.sh
```

## Measured evidence
[CI 49027454673](https://github.com/sguzman/ordina/actions/runs/49027454673) passed both toolchains after candidate formatting. Host output:

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
day=30 producer_shifts=60 jobless=0 wages=1380 food=180 unmet_food=0 producer_cash=400 net_financial=400 lender_cash=300 originated=0 principal=0 interest=0 principal_paid=0 interest_paid=0 missed=0 defaults=0 denied=0 prices=[6, 5] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=30 id=10 cash=58 income=480 food=60 unmet=0 arrears=[0, 0]
credit_household day=30 id=11 cash=58 income=480 food=60 unmet=0 arrears=[0, 0]
credit_household day=30 id=12 cash=26 income=420 food=60 unmet=0 arrears=[0, 0]
day=60 producer_shifts=120 jobless=0 wages=2760 food=360 unmet_food=0 producer_cash=700 net_financial=700 lender_cash=300 originated=0 principal=0 interest=0 principal_paid=0 interest_paid=0 missed=0 defaults=0 denied=0 prices=[6, 5] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=60 id=10 cash=108 income=960 food=120 unmet=0 arrears=[0, 0]
credit_household day=60 id=11 cash=76 income=960 food=120 unmet=0 arrears=[0, 0]
credit_household day=60 id=12 cash=0 income=840 food=120 unmet=0 arrears=[0, 0]
day=90 producer_shifts=180 jobless=0 wages=4140 food=540 unmet_food=0 producer_cash=1000 net_financial=1000 lender_cash=300 originated=0 principal=0 interest=0 principal_paid=0 interest_paid=0 missed=0 defaults=0 denied=0 prices=[6, 5] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=90 id=10 cash=158 income=1440 food=180 unmet=0 arrears=[0, 0]
credit_household day=90 id=11 cash=94 income=1440 food=180 unmet=0 arrears=[0, 0]
credit_household day=90 id=12 cash=0 income=1260 food=180 unmet=0 arrears=[0, 14]
credit_final days=90 stats=Stats { imported: 1080, input_used: 1080, produced: [540, 540, 540], consumed: [270, 270, 216], unmet: [0, 0, 54], exported: [270, 270, 324], expired: 0, shifts: [180, 90], jobless_days: 0, hires: 3, layoffs: 0, switches: 0, vacancies: 90, wage_due: 4140, wage_paid: 4140, missed_payments: 0, firm_revenue: [4860, 2052], operating_cost: [1080, 180] } loan=Loan { principal: 0, interest: 0, next_due: 0, missed_consecutive: 0, defaulted: false } credit=CreditStats { originated: 0, principal_paid: 0, interest_accrued: 0, interest_paid: 0, missed: 0, defaults: 0, denied: 0 } cash_total=20848 replay_equal=true
day=30 producer_shifts=60 jobless=0 wages=1380 food=180 unmet_food=0 producer_cash=400 net_financial=400 lender_cash=300 originated=0 principal=0 interest=0 principal_paid=0 interest_paid=0 missed=0 defaults=0 denied=0 prices=[6, 5] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=30 id=10 cash=58 income=480 food=60 unmet=0 arrears=[0, 0]
credit_household day=30 id=11 cash=58 income=480 food=60 unmet=0 arrears=[0, 0]
credit_household day=30 id=12 cash=26 income=420 food=60 unmet=0 arrears=[0, 0]
day=60 producer_shifts=79 jobless=20 wages=2398 food=238 unmet_food=122 producer_cash=54 net_financial=-210 lender_cash=60 originated=240 principal=240 interest=24 principal_paid=0 interest_paid=0 missed=3 defaults=1 denied=0 prices=[10, 9] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=60 id=10 cash=0 income=640 food=80 unmet=40 arrears=[7, 3]
credit_household day=60 id=11 cash=214 income=918 food=80 unmet=40 arrears=[0, 0]
credit_household day=60 id=12 cash=168 income=840 food=78 unmet=42 arrears=[0, 0]
day=90 producer_shifts=85 jobless=47 wages=3292 food=256 unmet_food=284 producer_cash=20 net_financial=-180 lender_cash=124 originated=240 principal=200 interest=0 principal_paid=40 interest_paid=24 missed=6 defaults=1 denied=0 prices=[8, 7] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=90 id=10 cash=287 income=1066 food=86 unmet=94 arrears=[0, 0]
credit_household day=90 id=11 cash=95 income=966 food=86 unmet=94 arrears=[0, 0]
credit_household day=90 id=12 cash=389 income=1260 food=84 unmet=96 arrears=[0, 0]
credit_final days=90 stats=Stats { imported: 522, input_used: 510, produced: [255, 255, 828], consumed: [129, 127, 245], unmet: [141, 143, 25], exported: [126, 128, 424], expired: 159, shifts: [85, 138], jobless_days: 47, hires: 4, layoffs: 2, switches: 3, vacancies: 42, wage_due: 3292, wage_paid: 3292, missed_payments: 0, firm_revenue: [2412, 2610], operating_cost: [1308, 276] } loan=Loan { principal: 200, interest: 0, next_due: 92, missed_consecutive: 3, defaulted: true } credit=CreditStats { originated: 240, principal_paid: 40, interest_accrued: 24, interest_paid: 24, missed: 6, defaults: 1, denied: 0 } cash_total=20848 replay_equal=true
day=30 producer_shifts=60 jobless=0 wages=1380 food=180 unmet_food=0 producer_cash=400 net_financial=400 lender_cash=300 originated=0 principal=0 interest=0 principal_paid=0 interest_paid=0 missed=0 defaults=0 denied=0 prices=[6, 5] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=30 id=10 cash=58 income=480 food=60 unmet=0 arrears=[0, 0]
credit_household day=30 id=11 cash=58 income=480 food=60 unmet=0 arrears=[0, 0]
credit_household day=30 id=12 cash=26 income=420 food=60 unmet=0 arrears=[0, 0]
day=60 producer_shifts=72 jobless=23 wages=2342 food=221 unmet_food=139 producer_cash=43 net_financial=43 lender_cash=300 originated=0 principal=0 interest=0 principal_paid=0 interest_paid=0 missed=0 defaults=0 denied=25 prices=[10, 9] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=60 id=10 cash=0 income=592 food=75 unmet=45 arrears=[13, 6]
credit_household day=60 id=11 cash=251 income=910 food=74 unmet=46 arrears=[0, 0]
credit_household day=60 id=12 cash=203 income=840 food=72 unmet=48 arrears=[0, 0]
day=90 producer_shifts=131 jobless=23 wages=3720 food=401 unmet_food=139 producer_cash=341 net_financial=341 lender_cash=300 originated=0 principal=0 interest=0 principal_paid=0 interest_paid=0 missed=0 defaults=0 denied=26 prices=[6, 5] targets=[3, 3] shop_stock=[0, 0] balanced=true
credit_household day=90 id=10 cash=41 income=1072 food=135 unmet=45 arrears=[0, 0]
credit_household day=90 id=11 cash=265 income=1388 food=134 unmet=46 arrears=[0, 0]
credit_household day=90 id=12 cash=127 income=1260 food=132 unmet=48 arrears=[0, 0]
credit_final days=90 stats=Stats { imported: 786, input_used: 786, produced: [393, 393, 696], consumed: [201, 200, 246], unmet: [68, 71, 24], exported: [192, 193, 356], expired: 94, shifts: [131, 116], jobless_days: 23, hires: 4, layoffs: 1, switches: 2, vacancies: 64, wage_due: 3720, wage_paid: 3720, missed_payments: 0, firm_revenue: [3627, 2272], operating_cost: [1290, 232] } loan=Loan { principal: 0, interest: 0, next_due: 0, missed_consecutive: 0, defaulted: false } credit=CreditStats { originated: 0, principal_paid: 0, interest_accrued: 0, interest_paid: 0, missed: 0, defaults: 0, denied: 26 } cash_total=20848 replay_equal=true
E04 bounded credit, adaptive retail and replay checks passed
```

Strict follow-up pending. These results concern the synthetic bounded lending contract and retail rules, not empirical claims.

Final strict [CI 49027745560](https://github.com/sguzman/ordina/actions/runs/49027745560) passed both toolchains without temporary formatting, all 39 unit tests and C01–C06/E01–E04 CLI checks. E04 complete; E05 next.
