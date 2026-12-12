# Provisional systems registry

This is an expandable research inventory, not the final game feature list. First-slice status indicates a narrow experimental subset only; no domains implemented at bootstrap. Candidate dependencies are interfaces to investigate, not a circular build ordering. See [registry.json](registry.json) for stable IDs and detailed hypotheses.

| ID | Domain | Scope | Status |
|---|---|---|---|
| S01 | Economy and retail | Household purchases, stocks, prices, expenses, supply and demand | first-slice |
| S02 | Finance and accounting | Cash, transfers, double-entry journal, debt, interest, credit, insurance | first-slice (cash only) |
| S03 | Households and employment | Income, schedules, vacancies, layoffs, consumption, budgets | first-slice (budget only) |
| S04 | Logistics and external economy | Regional deliveries, wholesale markets, transport costs, national shortages | first-slice |
| S05 | Psychology and social relations | Needs, habits, stress, trust, decisions, relationships | candidate |
| S06 | Politics and governance | Council, elections, budgets, public decisions, policy, competing interests | candidate |
| S07 | Information and media | Facts, awareness, reports, radio, podcasts, TV, editorial selection, misinformation | first-slice (text only) |
| S08 | Land, housing and zoning | Parcels, ownership, rent, land-use rules, permits, development | candidate |
| S09 | Infrastructure and maintenance | Roads, utilities, condition, failures, repairs, staffing, budgets | candidate |
| S10 | Mobility and transport | Walkability, road network, traffic, commutes, vehicles and deliveries | candidate |
| S11 | Hydrology and weather | Rain, runoff, infiltration, storage, drainage, flooding, demand | candidate |
| S12 | Ecology and environment | Soil, vegetation, pollution, habitats, weather response | candidate |
| S13 | Crime, justice and liability | Incidents, witnesses, reporting, investigation, due process, sanctions, civil liability | candidate |
| S14 | Demographics and life course | Household formation, age, births/deaths, migration, population | candidate |
| S15 | Health and care | Illness, injury, access, staffing, costs, recovery | candidate |
| S16 | Energy and utilities | Energy supply, loads, bills, water services, outages | candidate |
| S17 | Education and skills | Training, school capacity, skills, labor transitions | candidate |
| S18 | Culture and public life | Community institutions, associations, leisure, rituals, local norms | candidate |

## Example causal paths
- Wholesale disruption → delayed delivery → shop inventory → price or refusal → household spending → local reporting.
- Rain → runoff → road closure → missed deliveries → stock shortage → repair work → municipal budget debate.
- Zoning permit → land cover and housing supply → flood exposure, rent and tax base → political disagreements.
- Damage → liability/repair → lost use of asset → commuting and employment → household budget.
- Media selects and reports events → beliefs/attention → decisions; feedback may be delayed and heterogeneous.

These are hypotheses to test, not implemented mechanics. Distinguish hard conservation, behavioral assumptions, and institution-specific policy. A domain can be rejected, simplified, replaced or split. Record why; do not add empty frameworks merely to anticipate all candidates.

## Admission gate
Specify a player-observable consequence, needed upstream/downstream interfaces, a minimal model and competing alternatives, expected falsifiable behavior, invariants, time scale, test fixture, performance budget and limits. Implement only when campaign scope authorizes it. Prefer one meaningful coupling over many isolated shallow systems.
