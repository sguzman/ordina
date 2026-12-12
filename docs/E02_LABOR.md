# E02 — competing firms and labor

Versioned successor `Labor` (ORDE0002), one C02 Economy per world. E01 Circulation and its exact old replay remain intact. Reuse E01 goods and actors; add service firm ID 5, service commodity 4. Three workers, two firms, max two shifts per firm daily; player remains idle. Default cash region 20000, producer/shop/service firm 100 each, households 12 each, player 100. Synthetic nominal units only.

Daily order: retry existing wage arrears; import raw inputs into warehouse cap12; compute offers from available cash, raw stock and output capacity. Producer slot costs 6 raw units at current input price plus wage16; service slot costs operating payment2 plus wage14. Firms with unpaid arrears offer zero. Jobs matched to highest wage first; incumbent priority within a firm and ID tie-break, no search friction. Record offers (cash/cost/slots), transitions, vacancies and jobless worker-days. Committed operating payments enable completed shifts: each producer shift yields 3 milk and 3 bread from 6 raw; each service shift yields 6 same-day service units. Wholesale target3 per good at5 and exports max3 at4. Completed work creates explicit wage obligation and attempts settlement; prior obligations persist if payment fails, no phantom cash or double payment. Local households buy milk/bread at6 and services at2 if affordable, consumption tracked separately. Remaining services exported up to6 at5; unused service capacity expires as explicit sink. Service costs are abstract transfer to regional counterparty, not a real production recipe. No involuntary work on rejected operating payment; assignments and completed shifts differ. Layoff metric counts employed-to-jobless transitions, switches count employer changes (not separate layoffs/hiring). No severance, search duration, skills, labor law or loan model.

Accounting: cash constant; raw import = remaining + used; raw used = milk+bread produced; per-good production = remaining + export + consumption (+ expired service); wages earned = paid + outstanding. Earned wages tracked as liabilities by firm/worker, retry whole amount before next offers, no interest, not general credit. Bounded controls price1..1000 and max365 days. ORDE0002 header seven initial balances and input count, canonical 16-byte day/control records; no migration/checksum. Private event evidence only, no public labor media yet.

Matched 90-day baseline vs input cost 8 on days31–60, reset1 day61. Hypotheses: normal two producer and one service shifts daily; shock drains producer cash and reduces funded jobs, service firm absorbs some workers, joblessness can emerge. Restoration is not guaranteed. CLI reports 30-day windows, wages, vacancies, consumption/unmet demand, firms' cash and replay. Tests: competing offers, budget-driven job transitions, unpaid wage from destination overflow retry, no cash no work, invalid controls and persistence. Initial CI pending. No graphics or E03 work.

```sh
nix develop --command cargo run --locked -p ordina-cli -- labor-scenario normal 90
nix develop --command cargo run --locked -p ordina-cli -- labor-scenario shock 90
nix develop --command bash scripts/check.sh
```

Initial CI 49024813826 failed the extreme overflow test's assumption of guaranteed repayment by day three (actual outstanding 30). Corrected test separates persistent arrears from a nearby initial-balance scenario with successful prior-wage settlement. No payroll policy changed; corrected CI pending.

## Measured evidence
Corrected [CI 49025020538](https://github.com/sguzman/ordina/actions/runs/49025020538) passed both toolchains after candidate formatting. Host output:

```text
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 31 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
day=30 producer_shifts=60 service_shifts=30 jobless=0 hires=3 layoffs=0 switches=0 vacancies=30 milk=90 bread=90 services=90 unmet_milk=0 unmet_bread=0 unmet_services=0 producer_cash=400 service_cash=250 wage_due=1380 wage_paid=1380 outstanding=0 balanced=true
day=60 producer_shifts=60 service_shifts=30 jobless=0 hires=0 layoffs=0 switches=0 vacancies=30 milk=90 bread=90 services=90 unmet_milk=0 unmet_bread=0 unmet_services=0 producer_cash=700 service_cash=400 wage_due=1380 wage_paid=1380 outstanding=0 balanced=true
day=90 producer_shifts=60 service_shifts=30 jobless=0 hires=0 layoffs=0 switches=0 vacancies=30 milk=90 bread=90 services=90 unmet_milk=0 unmet_bread=0 unmet_services=0 producer_cash=1000 service_cash=550 wage_due=1380 wage_paid=1380 outstanding=0 balanced=true
final days=90 stats=Stats { imported: 1080, input_used: 1080, produced: [540, 540, 540], consumed: [270, 270, 270], unmet: [0, 0, 0], exported: [270, 270, 270], expired: 0, shifts: [180, 90], jobless_days: 0, hires: 3, layoffs: 0, switches: 0, vacancies: 90, wage_due: 4140, wage_paid: 4140, missed_payments: 0, firm_revenue: [4860, 1890], operating_cost: [1080, 180] } jobs=[Some(AccountId(3)), Some(AccountId(3)), Some(AccountId(5))] events=3963 transactions=1710 cash_total=20436 replay_equal=true
day=30 producer_shifts=60 service_shifts=30 jobless=0 hires=3 layoffs=0 switches=0 vacancies=30 milk=90 bread=90 services=90 unmet_milk=0 unmet_bread=0 unmet_services=0 producer_cash=400 service_cash=250 wage_due=1380 wage_paid=1380 outstanding=0 balanced=true
day=60 producer_shifts=10 service_shifts=56 jobless=24 hires=0 layoffs=1 switches=1 vacancies=4 milk=18 bread=18 services=90 unmet_milk=72 unmet_bread=72 unmet_services=0 producer_cash=36 service_cash=374 wage_due=944 wage_paid=944 outstanding=0 balanced=true
day=90 producer_shifts=59 service_shifts=31 jobless=0 hires=1 layoffs=0 switches=1 vacancies=29 milk=90 bread=90 services=90 unmet_milk=0 unmet_bread=0 unmet_services=0 producer_cash=334 service_cash=523 wage_due=1378 wage_paid=1378 outstanding=0 balanced=true
final days=90 stats=Stats { imported: 774, input_used: 774, produced: [387, 387, 702], consumed: [198, 198, 270], unmet: [72, 72, 0], exported: [189, 189, 351], expired: 81, shifts: [129, 117], jobless_days: 24, hires: 4, layoffs: 1, switches: 2, vacancies: 63, wage_due: 3702, wage_paid: 3702, missed_payments: 0, firm_revenue: [3492, 2295], operating_cost: [1194, 234] } jobs=[Some(AccountId(3)), Some(AccountId(3)), Some(AccountId(5))] events=3696 transactions=1416 cash_total=20436 replay_equal=true
E02 competing employment and cost shock checks passed
```

Strict follow-up pending. Results describe the synthetic fixture, not empirical labor market estimates. No guarantee of recovery or indefinite sustainability.

Final strict [CI 49025302182](https://github.com/sguzman/ordina/actions/runs/49025302182) passed both toolchains without temporary formatting, all 31 unit tests and C01–C06/E01/E02 CLI checks. E02 complete; E03 next.
