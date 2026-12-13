# C13 — The Social Fabric (H01–H07)

Owner explicitly authorized this bounded headless tranche on 2026-12-13 following E12. H07 is the next mandatory owner-review gate. The economy remains authoritative; social mechanics observe its consequences and do not alter economic policy during this tranche.

| ID | Campaign | Scope | Acceptance gate |
|---|---|---|---|
| H01 | Persistent individuals | Stable resident IDs and household binding; seed-derived dispositions and bounded initial psychological state; independent social save envelope around the authoritative economy. | Same seed and inputs produce identical residents and trajectories; valid IDs and scores; economic transparency; malformed saves and rejected inputs do not mutate state. |
| H02 | Experiences and psychological dynamics | Daily firsthand experiences from economic checkpoints; bounded memory and deterministic adaptation, stress, perceived security, energy, optimism and belonging. | Matched shocks and recovery distinguish dispositions, retain provenance, avoid double-counting experiences, preserve bounded state and replay. |
| H03 | Autonomous daily life | Finite time budget; economically authoritative work obligations, rest, solitude, leisure and social activity choices. | Feasible daily schedules; autonomous activity without player; explainable heterogeneous choices; no duplicate employment or extra resources. |
| H04 | Social relationships | Directional ties, trust, familiarity, affinity/tension, reciprocity, interaction history and decay. | Only actual encounters update ties; asymmetry and repair demonstrable; no self-ties or invalid IDs; deterministic replay. |
| H05 | Knowledge, beliefs and gossip | Firsthand observations, bounded attributed claims, testimony, source credibility and conflicting beliefs. | No private-state leakage or omniscience; distinguish claims from truth; controlled rumor and correction experiments. |
| H06 | Mutual support and community resilience | Voluntary nonmaterial support with finite time and capacity; acceptance, refusal, companionship and cooperation. | Matched material trajectories isolate social effects; assistance consumes finite time; rejection possible; no fabricated goods, cash or guaranteed recovery. |
| H07 | Integrated social review | 90/365-day matched baselines, hardship, recovery, isolation, unequal resources, misinformation and support experiments; privacy, compatibility, performance and limitations. | Strict host/Nix, deterministic rows, economic regressions, reproducible evidence and owner-review stop gate. |

## Architecture and boundaries

- A small provisional cast anchored to existing household accounts. Start with the three existing representative workers/residents; accounts representing institutions are not assumed to be people. No committed final roster, names, diagnoses or demographic traits.
- Persistent individual identity, distinct seeded dispositions, bounded psychological variables, personal experiences, directed relationships and finite-time activity. Every numerical parameter is a synthetic design choice, not a clinical scale or empirical estimate.
- Social state is separate from the checked economic ledger. The existing ORDE0005–0010 formats, trajectories and evidence remain unchanged. A versioned social envelope wraps an ORDE0010 checkpoint. Privileged inspection is distinct from an agent's own knowledge. No social feedback into the economy or material transfers until explicitly authorized separately.
- Maximum 365 days; deterministic integer arithmetic; no external service, LLM, dependency or renderer. Nonmaterial support only. No politics, crime, religion, birth/death/migration, final worldbuilding, or release.
- Each campaign must pass strict host/pinned Nix, retained economic regressions and reproducible evidence before closure. Record failures rather than tuning them away. Batch human review at H07; stop after H07.

## Experiments

Prolonged unemployment, collapse, recovery, unequal prosperity, isolation, false rumors and mutual support. These are hypotheses, not desired scripted outcomes. Compare matched economic trajectories; preserve differences between observed facts, agents' beliefs and counterfactual model results. Public outputs aggregate-only unless explicitly designed as diegetic attributed testimony.

## Current state

H01 candidate implementation; H02–H07 pending. See [H01 specification](H01_INDIVIDUALS.md).

H01 complete — strict CI 49062013587. H02 active; see [bounded design](H02_EXPERIENCES.md).

H02 complete — strict CI 49063653003; H03 active, [bounded design](H03_DAILY_LIFE.md).

H03 complete — strict CI 49065273037; H04 active, [bounded design](H04_RELATIONSHIPS.md).

H04 complete — strict CI 49122032399; H05 active, [bounded design](H05_BELIEFS.md).

H05 complete — strict CI 49129265143; H06 active, [bounded design](H06_SUPPORT.md).

H06 complete — strict CI 49131003117; H07 active, [integrated review](H07_INTEGRATED_REVIEW.md). Stop at owner gate after verified closure.

H07 complete — strict CI 49135508533; [integrated review](H07_INTEGRATED_REVIEW.md) and [evidence](H07_EVIDENCE.json). C13 complete; mandatory owner review gate reached. No further scope authorized.
