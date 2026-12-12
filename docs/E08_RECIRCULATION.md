# E08 — Financial recirculation

## Problem and controlled experiment

E07 baseline annual regional cash falls from 20,000 to 9,230; with 1,500 it ends at 2, all household cash is exhausted, and providers retain 632. This is a stock-flow diagnosis, not proof that any one balance causes hardship. Preserve ORDE0005 exactly and introduce a versioned opt-in successor policy with explicit, bounded provider expenditure for actual local services and regional inputs. Do not merely transfer all profits to the region on a timer: spending must have a named economic purpose and, for goods or services, an actual delivered quantity or documented external boundary cost. Regional receipts may finance future exports only through the existing ledger. Retained reserves and unmet orders remain possible.

## Acceptance

- No changes to existing fixture trajectories or archived E06/E07 evidence.
- Same initial cash/stock, matched retained vs recirculated policies, normal and low opening reserves, 90 and 365 days; use E07-style account reconciliation and explicit purpose labels.
- Preserve financial, physical, wage, bill, debt and external boundary balances; record provider receipts and outlays separately, no hidden money or bailout.
- Demonstrate the purchased services or inputs and corresponding finite capacity; compare food, joblessness, arrears, regional cash, provider cash and unsuccessful attempts. Improvement is a hypothesis, not a required outcome.
- Version replay of new policy and verify deterministic output, rejection atomicity, checkpoint recovery, and strict host/Nix CI.
- If the service production phase cannot support this coherently, separate bounded provider purchase phase before expiry and document phase ordering; do not count provider purchases as household consumption. No new domain, graphics, or manual QA.

Status: active design, implementation not yet started.

## Candidate policy

ORDE0006 identifies opt-in recirculation; ORDE0005 retains existing byte format and default behavior. Each seventh day after household purchases and before service exports, the landlord requests six local maintenance units at three monetary units each and the utility requests four regional raw supply units at the current input quote. Both retain ten cash units, and actual delivered quantities are bounded by cash and seller inventory. No credit or forced transfer. Raw purchases use residual regional input stock, so can be zero; maintenance competes with regional service export orders and can displace revenue. Each purchased unit is consumed immediately in a separate provider stock-flow account; neither is household consumption or a claim that housing quality changed. Named provider orders record requested/delivered quantities and prices; actual receipts and expenditures reconcile with bill payments. No new production technology or provider quality dynamics. E08 measures these synthetic policies, not optimized economic performance. Tests cover eight matched cases and unfunded/zero supply procurement, snapshots, replay and diagnostic reconciliation. Candidate CI pending; formatting, compilation and numerical results unverified.

## Verified results

Strict [CI 49034280626](https://github.com/sguzman/ordina/actions/runs/49034280626) at 73d653fecd9ea10f66a9898358683feb6d0f8629 passed 50 tests, previous regressions and eight repeated policy rows in host and pinned Nix, with exact agreement. [Full evidence](E08_EVIDENCE.json). Low-reserve annual food 548→626 (+14.2%), unemployed worker-days 840→804, wages 3902→4464, trades 1692→2032, unpaid bills 2176→2065. Provider spending 276 (138 maintenance, 138 inputs); all households still end at zero cash, region at 2 and service firm at 4. Normal annual food 2190 unchanged, region closes 9230→10250, service firm 2912→2504: maintenance purchases at 3 displace exports at 5; 204 units purchased locally, regional export value falls 1020. Utility receives no supplies in normal cases because producers consume all raw inventory first. Low-reserve maintenance delivery stalls at 46 units after first 90 days; utility procurement consumes residual stock. This policy is not a universal recovery mechanism; no maintenance quality dynamics, provider contract competition or empirical calibration. E08 complete.
