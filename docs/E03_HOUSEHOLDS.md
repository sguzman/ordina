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
