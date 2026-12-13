# H03 — Autonomous daily life

## Bounded design

Introduce opt-in ORDSOC03 over unchanged ORDE0010, preserving ORDSOC01–02 exact replay. Model one daily 24-hour allocation per resident after the economic day is settled. Record actual employment assignment and distinguish it from verified completed production; a provisional eight-hour work reservation for an assigned resident is a scheduling assumption, not measured work. Reserve two hours for essential personal routines and eight hours minimum rest; remaining hours allocated among additional rest, solitude, leisure and a social-availability window. No travel, simultaneous encounters, extra jobs or economic spending. H04 will match social availability to actual encounters; H03 availability alone does not change relationships or belonging.

Use deterministic bounded choices driven by the resident's own psychology, hardship, sociability, routine preference and prior routine, with a stable tie-breaking rule. Record the available budget, decision inputs and chosen allocations, including rejected alternatives or ranked marginal priorities. Preserve H02 experience and psychological equations unchanged in H03; do not double-count rest as recovery. Keep a bounded recent schedule history and cumulative activity totals. No clinical interpretation or claim that unemployment implies leisure.

## Acceptance gates

- Every resident-day has exactly 24 hours; all activities nonnegative, no overlapping hours, minimum personal routines/rest and work reservation consistent with assignment. No unassigned resident receives work time.
- Controlled equal-psychology cases with differing dispositions and equal-disposition cases with differing hardship yield interpretable choices. Test routine persistence, zero free time constraints where applicable, and no fabricated social encounter.
- Matched 3 seeds × 2 reserve levels × 2 horizons (90/365) × baseline/shock = 24 rows; compare full economic state and H02 psychology/history against independent ORDSOC02 with identical inputs; compare chunked daily execution, midpoint and final replay. Report activity totals and variability, not unique interactions.
- Preserve prior formats and all E01–E12/H01–H02 regression gates, strict host/Nix and repeated identical rows. Archive before H04.

Status: active design, implementation pending.

## Candidate implementation

ORDSOC03 adds a daily time allocation after H02 observation, with 8h work reservation for assigned employment, 2h personal routines, minimum 8h rest. The remaining 6h or 14h are assigned one hour at a time to extra rest, solitude, leisure or social availability. Base priorities: rest=30+(100-energy)/2+hardship/3; solitude=20+(100-sociability)/2+stress/3; leisure=25+energy/3+optimism/3-hardship/3; social=15+2*sociability/3+belonging/5-stress/2. Subtract 16 per previously assigned discretionary hour in that category, add routine_preference/4 while below yesterday's allocation. Ties favor rest, solitude, leisure, then social. Integer arithmetic; no claim of calibrated utility. Priorities, prior schedule, inputs, allocations and day retained for 30 days; lifetime hours and number of changed allocations counted. No actual time-of-day placement or contact yet, no material or psychological feedback. The same economic input log and seed reconstruct all schedules. All older envelopes retain their behavior. Candidate tests: controlled preferences, hardship, routine persistence, time accounting, chunked replay, rejected input atomicity, 24 matched H02/H03 scenarios. Runtime verification pending.

## Verified results

[Strict CI #78](https://github.com/sguzman/ordina/actions/runs/49065273037) at f4036f719a23842edbb1a39c0a9b98d72460d2e0: 66 core + 3 integration tests per toolchain, 24 repeated byte-identical rows matching host/Nix. [Evidence](H03_EVIDENCE.json). All daily time budgets total 24h; H02 histories, psychology and economy remain exactly equal. Seed0 high-reserve 365d social availability per resident normal [365,0,1087]h versus shock [345,2,720]h. Low-reserve normal [387,286,1092]h versus shock [361,41,994]h. Resident2 high-reserve normal has zero social availability despite discretionary time; isolation is a model possibility, not a prescribed outcome. Hours are budget reservations, not measured work, scheduled timestamps or actual contacts. H03 complete.
