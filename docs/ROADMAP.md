# Campaign roadmap

C00–C06 are the proposed initial bounded development tranche; continue sequentially within that tranche at the owner's direction. C06 is a consolidated review and stop gate. C07–C17 remain candidate campaigns, not authorized production or fixed ordering. Owner approved an intervening economic depth tranche E01–E06 on 2026-12-12; see [economic roadmap](ECONOMIC_TRANCHE.md). E06 is the next stop gate. Reprioritize based on evidence and owner direction. No release or final roster commitment.

| ID | Campaign | State | Scope | Acceptance gate |
|---|---|---|---|---|
| C00 | Bootstrap | Complete — repository/registry verified | Charter, registry, roadmap, architecture, durable handoff | Repository files verified; no runtime claim |
| C01 | Reproducible headless kernel | Complete — strict CI 49008016320 | Rust workspace; pinned Nix devshell; locked dependencies; deterministic clock/seed; headless CLI; CI; basic save/load schema | One command runs checks; identical seeded runs; save/load continuation matches; no renderer |
| C02 | Economic transaction spine | Complete — strict CI 49011777953 | Typed IDs; currency minor units; atomic transfers, inventory and ledger; player and shop; budgets | Conservation, rejection atomicity, idempotence/replay, negative balances forbidden unless explicitly modeled |
| C03 | The milk supply chain | Complete — strict CI 49015274929 | One provisional commodity, shop stock, opening hours, supplier, delayed deliveries, exogenous national shortage, inventory and price rules | Normal, unaffordable, out-of-stock and delayed delivery cases emerge from state; causal trace identifies inputs |
| C04 | An autonomous hamlet | Complete — strict CI 49016213452 | Small fixture of households, schedules, wages/expenses and consumption; run without player | NPC decisions affect shop and household state; no idle-player stall; multiday invariant checks and sensitivity |
| C05 | World explains itself | Complete — strict CI 49017837442 | Event journal; fact vs claim; text radio/news reports; inspector; causal drilldown; no privileged data for diegetic media | Every factual headline traces to event(s); no generated facts; observe national shortage reaching shop; one-command scenario report |
| C06 | First integrated headless review | Complete — strict CI 49019305216; owner review gate | Run baselines/shocks, multiple seeds, replay/save, performance, model limitation audit; compact owner review | Milk outcomes causally distinct, evidence archived; stop for owner choice on next phase |
| C07 | Low-poly 3D thin client | Deferred until economic review | Evaluate small renderer choices with actual Linux build; tiny streets, shop, player camera; simulation independent | Walk through scene from authoritative state; time continues; no engine rewrite or final art |
| C08 | Playable milk errand | Deferred until economic review | Walking, basic interaction, shop purchase, clock, readable feedback, failure alternatives | Same headless scenario outcomes from physical interaction; real input and owner playtest |
| C09 | Maintenance and mobility | Candidate | Condition, failures, work orders, repair businesses, routes, vehicle prototype if useful | Damage creates costs and repair work, closure alters logistics; recoverable failures |
| C10 | Hydrology and ecology | Candidate | Weather forcing, land cover, drainage, storage, runoff and local ecological state | Conservation; flood impacts routes, utilities, maintenance and businesses; sensitivity tests |
| C11 | Politics, zoning and public finance | Candidate | Parcels, permits, council decisions, tax and spending constraints, competing preferences | A zoning decision affects development and runoff; funded vs unfunded repairs; explainable political outcomes |
| C12 | Labor, household and finance depth | Partial scope authorized in E01–E06 | Wages, vacancies, layoffs, rent, debt/credit, insolvency and stress | Shock transmission through budgets, jobs and shops; no unexplained money; distributional metrics |
| C13 | Psychology and social life | Candidate | Bounded decisions, schedules, needs, trust, networks, belief updates | Measured heterogeneous responses; understandable choices; no omniscience |
| C14 | Justice, damage and liability | Candidate | Crime/damage incidents, witness knowledge, reporting, procedures, liability/repair | Evidence vs truth; cases progress in time; damage propagates; no obligatory crime gameplay |
| C15 | Media ecology | Candidate | Domain-specific outlets, editorial selection, radio/podcast/TV formats, audience awareness, possible feedback | Same events produce differing attributed interpretations; truth/claims distinguished; player can tune in without admin UI |
| C16 | World boundary and long horizon | Partial scope authorized in E05–E06 | Regional/national aggregate expansion; weather and economic trajectories; migration and services only as selected | Stable multi-timescale runs; sensitivity and external balance; no unnecessary whole-country simulation |
| C17 | Integrated living hamlet review | Candidate gate | Cross-domain scenarios, idle and meddling player, save compatibility, performance, usability, evidence; prune weak systems | Owner chooses keep/refine/park; no release commitment |

## Execution rules
- Every campaign starts with current head, bounded hypothesis, dependencies and explicit exclusions. Use small reversible commits.
- Run relevant automated tests, capture real evidence, record failures and limitations; no invented results. Restore strict checks before claiming complete.
- Batch owner QA at gates; do not interrupt for minor implementation choices. Ask for decisions only when irreversible or reserved choices are essential.
- Persist state, exact launch commands and next actionable step. Stop at the authorized gate. Later campaigns require approval.
- No premature large art pipeline, engine overhaul, real-world data acquisition expense, monetization or launch. Test representative subsystem interactions first.

## Initial phase success
The first slice is successful if a seeded tiny hamlet keeps functioning without the player, a simple milk purchase may succeed or fail for distinct modeled reasons, and the player/observer can trace those reasons through multiple interacting systems. A pretty world without this behavior does not pass.

## E07–E12 — economic resilience

Owner authorized further headless economic development after E06. See [bounded resilience roadmap](RESILIENCE_TRANCHE.md). E07 candidate implementation; E12 next owner review stop gate. C07/C08 remain deferred.

E07 complete — strict CI 49033001337; E08 active, design recorded in [E08](E08_RECIRCULATION.md).

E08 complete — strict CI 49034280626; E09 active, design recorded in [E09](E09_ALLOCATION.md).

E09 complete — strict CI 49048106940; E10 active, design recorded in [E10](E10_RECOVERY.md).

E10 complete — strict CI 49054285491; E11 active, design recorded in [E11](E11_OBSERVABILITY.md).

E11 complete — strict CI 49055732831; E12 active as final integrated review and owner stop gate, specified in [E12](E12_INTEGRATED_REVIEW.md).

E12 complete — strict CI 49056110223; E07–E12 tranche complete. Stop for owner review; see [integrated report](RESILIENCE_REVIEW.md).

## H01–H07 — The Social Fabric

Owner authorized partial C13 scope on 2026-12-13. See [bounded social roadmap](SOCIAL_TRANCHE.md). H01 candidate implemented; H07 next mandatory stop gate. E12 remains archived and verified. No graphics or economic-policy expansion.

## Infrastructure and civic systems

Owner authorized Electrical Fabric, Water Fabric, Civic Justice, and Municipal Finance and Logistics in that order. See [the complete execution roadmap](INFRASTRUCTURE_ROADMAP.md) for slices, dependencies and acceptance checks.
