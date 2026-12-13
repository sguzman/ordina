# Ordina — Integrated economic resilience review

**Status:** E07–E12 engineering tranche complete. This report is the owner stop gate. No further economic-policy changes, graphics or gameplay integration are authorized by this tranche.

## Verification

[Strict CI #71](https://github.com/sguzman/ordina/actions/runs/49056110223) passed on host and pinned Nix. Each toolchain passed 57 core tests and 3 integration tests. The 48-row integrated matrix was repeated byte-for-byte and matched exactly across both toolchains. All prior E07–E11 evidence fixtures were rerun twice by the same strict script.

[Full E12 evidence](E12_EVIDENCE.json) contains every row and exact synthetic inputs. The matrix covers six snapshot formats (ORDE0005–ORDE0010), two regional reserve levels (1,500 and 20,000), two horizons (90 and 365 days), and normal versus a combined 30-day supply/export/credit interruption. Every row passed snapshot magic, midpoint restore, continued replay, balanced state, 11-account cash/receipt reconciliation, and food accounting checks.

## Integrated findings

### 1. Abundance hides most policy differences

At high reserves in the normal 365-day scenario, all six versions deliver 2,190 food servings, no unmet food, and zero jobless worker-days. Recirculation still changes institutional cash positions: ORDE0006 moves 612 units through provider maintenance, raises regional closing cash from 9,230 to 10,250, and reduces service-business closing cash from 2,912 to 2,504. It does not improve household food outcomes in this abundant baseline.

### 2. Recirculation helps, but does not cure low-reserve hardship

At low reserves over 365 normal days, ORDE0005 produces 548 servings, 1,642 unmet servings and 840 jobless worker-days. ORDE0006 produces 626 servings, 1,564 unmet servings and 804 jobless worker-days. ORDE0007 and ORDE0008 match these aggregate totals in this integrated matrix. Household distribution remains a separate question; E09's dedicated tests provide the distributional evidence.

### 3. Recovery credit is conditional and can fail

At low reserves over 365 normal days, ORDE0009/0010 produce 643 servings, 1,547 unmet servings and 796 jobless worker-days, with 40 service-loan principal still outstanding. E10's detailed evidence records this low-reserve case as a default. A restart loan therefore does not imply solvency.

During the combined 30-day shock at low reserves over 365 days, ORDE0009/0010 produce 582 servings versus 542 for ORDE0008, reduce unmet servings from 1,648 to 1,608, and reduce jobless worker-days from 849 to 815. The service loan is fully repaid in this scenario.

### 4. Recovery matters most when a viable business is interrupted in an otherwise funded region

During the combined shock at high reserves over 365 days, ORDE0005 produces 1,162 servings, 1,028 unmet servings and 515 jobless worker-days. ORDE0009/0010 produce 2,075 servings, 115 unmet servings and 59 jobless worker-days, with 354 service shifts versus 49 in the legacy policy. The service loan is repaid. This is a strong result in a deliberately synthetic scenario, not evidence of real-world calibration or a general guarantee.

### 5. Allocation and rotation are not interchangeable with productive capacity

E09's dedicated experiment found that dividing food access into rounds improved distribution relative to fixed priority; daily rotation added comparatively little. The integrated aggregate matrix confirms that ORDE0007/0008 often match ORDE0006 in totals. Allocation fairness must not be inferred from aggregate production or food totals alone.

## Unresolved limitations

- Provider shortfalls still lack pre-order cash and seller-inventory snapshots in some cases. E11 correctly leaves these causes unresolved.
- Bill arrears are observable as balances, but the exact unpaid portion per due event is not explicitly recorded.
- Loan parameters, reserve floors, demand signals, service prices and shock schedules are synthetic design choices, not empirically calibrated.
- E08 provider maintenance consumes a service unit but does not yet model durable building-condition improvement.
- E09's deterministic priority rotation is one allocation mechanism, not a universal fairness criterion.
- E10 permits default and does not guarantee durable recovery. A defaulted debt remains a liability.
- E11 counterfactuals compare one differing non-time input under the same opening and horizon. They are model counterfactuals, not observed history.
- No market-clearing, household utility, welfare, price calibration or long-run macroeconomic validity claim is established by these experiments.

## Version and campaign disposition

| Version | Policy | Disposition |
|---|---|---|
| ORDE0005 | Legacy baseline | Preserved |
| ORDE0006 | Provider recirculation | Preserved |
| ORDE0007 | Phased fixed allocation | Preserved |
| ORDE0008 | Rotated allocation | Preserved |
| ORDE0009 | Recovery credit | Preserved |
| ORDE0010 | ORDE0009 + private diagnostic events | Preserved |

E07 cash-flow diagnostics, E08 recirculation, E09 allocation, E10 business recovery, E11 causal observability and E12 integrated review are complete. Full campaign evidence is archived separately in E07–E12 evidence JSON files.

## Owner decision

The engineering acceptance criteria for this tranche are satisfied. Stop here. Human inspection is required before any new economic mechanism, parameter tuning, presentation layer, or gameplay integration is started.
