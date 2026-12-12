# The milk experiment (C01–C06)

Purpose: test whether independent economic and informational processes can make an ordinary objective interesting without authoring a quest chain.

## Minimal fixture (provisional)
One shop, a regional supplier, a few households including a player household, a commodity (milk), opening hours, finite cash and finite inventory. No country, currency, population or final map implied. Use fictional synthetic data. Begin with cash/inventory accounting and explicit external sources/sinks. Add schedules, income and autonomous consumption only after atomic transactions work.

## Scenarios
| Fixture | Intervention | Expected observable difference |
|---|---|---|
| Baseline | Stock and sufficient funds | Purchase succeeds; stock and balances update |
| Cash constraint | Same stock; insufficient funds | Purchase rejected, no partial mutation; explicit reason |
| Inventory constraint | Same cash; no stock | Rejection due to shortage; supplier arrival may resolve |
| Closed shop | Arrive outside opening hours | Rejection distinct from lack of stock or cash |
| Regional/national shock | Delivery delay or changed wholesale cost | Stock path and/or price differs from baseline; causal link to boundary input |
| Idle citizen | No player commands for several simulated days | Households and shop continue acting |
| Meddling | Player purchases available stock or abstains | Different downstream outcomes through ordinary rules; not guaranteed catastrophe |

For counterfactual tests use matched seeds/initial states and vary one declared input. Include normality and recovery, not only failures. Price adjustment is a model hypothesis, not a universal economic claim. Record time, shop inventory, household balances, external transfers, deliveries, rejected purchase reasons and relevant event IDs.

## Observation
Start with CLI scenario output, event journal and text media briefs. Show how an event happened and what facts an outlet can actually know; no invented news. The user can inspect the causal chain through debug views, not necessarily through an in-world omniscient menu.

## Gate
C06: archived results and reproducible commands, deterministic replay/save equivalence, invariant and shock tests, observed idle behavior, known model shortcomings and a small owner-facing report. Do not start renderer or later domain campaigns automatically.
