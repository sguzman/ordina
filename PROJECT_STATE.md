# Project state — 2026-12-13

H01–H02 complete. H02 strict CI 49063653003 at e91a278a56edc2e9e183a7748b06bda163b889df passed host/Nix (63 core + 3 integration tests), 24 exact repeated rows. Evidence docs/H02_EVIDENCE.json. Seed0 high-reserve resident1 stress day60 15 normal/99 shock; day90 15/24; day365 both15. Low-reserve annual stress saturates100 for seed0; explicitly synthetic limitation. Exact economic equality, memory bound and replay verified.

Active H03 design docs/H03_DAILY_LIFE.md: ORDSOC03 finite 24h daily allocations with work reservation, rest, personal routines, solitude, leisure and social availability. No actual social encounters until H04; no modification to H02 psychological dynamics or economics. Implement and verify before H04. H07 stop gate.

## Prior checkpoint
# Project state — 2026-12-13

H01 verified complete (CI 49062013587, 60 core + 3 integration tests, 12 exact rows), evidence docs/H01_EVIDENCE.json. H02 candidate implemented: ORDSOC02 opt-in, 30-day own-household memory, decaying hardship, bounded integer psychological updates with stress-sensitivity differences; belonging unchanged. Daily observation source event ranges, replay, no economic feedback, 24 matched cases; strict CI pending. Preserve ORDSOC01 and all economic regressions. Verify and archive H02 before H03. H07 owner stop gate.

## Prior checkpoint
# Project state — 2026-12-13

H01 complete: strict CI 49062013587 at 1c09e545a5bb67beccba3bb7a8dd18aa52979b7a passed host/Nix (60 core + 3 integration tests each); 12 repeated exact matched rows. Evidence docs/H01_EVIDENCE.json. Daily full economic equality, stable identity and immutable seeded psychology verified.

Active H02 design docs/H02_EXPERIENCES.md: separate ORDSOC02 opt-in, own-household daily experience, bounded recent memory, decaying hardship and gradual bounded psychology; same economy, no social interactions or material feedback. Implement, verify and archive before H03. H07 stop gate. E01–E12 remain archived.

## Prior checkpoint
# Project state — 2026-12-13

Owner authorized C13 — The Social Fabric, H01–H07, following E12 review. New roadmap docs/SOCIAL_TRANCHE.md; H07 owner stop gate. E07–E12 remain complete. No changes to economic behavior, no graphics or additional domains.

Active H01 candidate: crates/ordina-core/src/social.rs, separate ORDSOC01 envelope over unchanged ORDE0010; 3 stable provisional resident identities, bounded deterministic dispositions and immutable initial psychology; administrative own-household projection. Tests for invalid snapshots, atomic input rejection and 12 daily matched economic/replay cases. H01 unverified: inspect strict CI, resolve any issues, archive exact host/Nix evidence; then H02. H02–H07 pending.

## Historical record
# Project state — 2026-12-13

E07–E12 complete. Strict [CI #71](https://github.com/sguzman/ordina/actions/runs/49056110223) passed host and pinned Nix: 57 core + 3 integration tests each; 48 integrated rows repeated byte-identically and matched cross-toolchain. All prior E07–E11 evidence fixtures rerun twice. E12 verified ORDE0005–ORDE0010 snapshot magic, midpoint restore, continued replay, balanced state, 11-account cash/receipt audit and household food accounting across two reserve levels, 90/365-day horizons, normal/combined 30-day shock. Evidence docs/E12_EVIDENCE.json. Integrated findings and limitations docs/RESILIENCE_REVIEW.md.

**STOP — OWNER REVIEW REQUIRED.** Do not start new economic behavior, parameter tuning, graphics or gameplay integration until owner reviews the report and chooses the next scope.

## Historical record
# Project state — 2026-12-13

E07–E10 complete and archived. E11 complete at CI 49055732831 (host/Nix 56 core + 3 integration tests each, four deterministic trace rows); evidence docs/E11_EVIDENCE.json. ORDE0010 is diagnostic-only; ORDE0005–0009 unchanged. One-input counterfactual includes source event/receipt ranges.

Active E12 final review: test-only matrix covers six snapshot versions ORDE0005–0010 × two reserve levels × 90/365 days × normal/combined 30-day supply/export/credit shock = 48 cases. Checks exact version magic, midpoint restore, continued replay equality, balanced state, 11-account ledger reconciliation, and food accounting. Strict CI repeats rows byte-for-byte and across host/Nix. No economic behavior changes. Inspect CI, correct any issues, archive evidence and integrated report. Then STOP for owner review; no graphics or further policy changes.

## Historical record
# Project state — 2026-12-13

E07–E10 complete and archived. E11 complete: ORDE0010 private diagnostic-only successor, legacy ORDE0005–0009 preserved. Strict [CI 49055732831](https://github.com/sguzman/ordina/actions/runs/49055732831) passed host and pinned Nix (56 core + 3 integration tests each), four trace outputs repeated identically and matched across toolchains. Evidence docs/E11_EVIDENCE.json. Observed/mechanistic/unresolved classes and one-input deterministic counterfactual comparisons include event/receipt source ranges. 30d supply-capacity counterfactual 0 vs3: food0→78, unmet180→102, jobless30→17, producer shifts0→13, wages840→1048, bill arrears32→7. Model counterfactual only. Provider shortfall and per-due bill provenance remain explicitly unresolved.

Active E12 final integrated review and owner stop gate: docs/E12_INTEGRATED_REVIEW.md. Consolidate and rerun archived E07–E11 evidence, compatibility and accounting matrix, policy interactions, private distributional data and aggregate public outputs; strict host/Nix and byte-identical repeated evidence. No graphics, parameter tuning, or new economic behavior. Stop for owner review after E12.

## Historical record
# Project state — 2026-12-13

E10 complete and verified at CI 49054285491 (host/Nix, 52 core + 3 integration tests each, 32 identical matched rows). Evidence docs/E10_EVIDENCE.json.

E11 ORDE0010 candidate: private event-level FoodShortfall instrumentation; read-only event/receipt traces; observed outcomes explicitly separated from mechanistic and unresolved explanations; aggregate-only public summary. Paired deterministic counterfactual API requires same opening, equal horizon and exactly one differing non-time input, labels results Counterfactual. Legacy ORDE0005–0009 trajectories and snapshots preserved. E11 host tests 55 core + 3 integration passed at CI 49055363995; pinned Nix passed there too. Current extended counterfactual tranche is unverified; inspect strict CI, archive repeated trace/counterfactual outputs, and correct issues. E12 integrated review remains stop gate. No graphics.

## Historical record
# Project state — 2026-12-13

E10 complete and verified at CI 49054285491 (host/Nix, 52 core + 3 integration tests each, 32 identical matched rows). Evidence docs/E10_EVIDENCE.json. Service credit can restart funded businesses; some scenarios repay, low-reserve scenarios can default.

E11 candidate implemented in causality.rs with ORDE0010. Adds private per-meal shortfall events only in observability policy; previous ORDE0005–0009 event/snapshot formats unchanged. Trace findings cite event IDs and matching successful receipt IDs; separates observed retail rejection types, unpaid bills, unfunded offers, missed-loan defaults and unresolved provider shortfalls. Public summary only aggregate event counts. Three tests and repeated deterministic evidence in strict CI. Candidate unverified; inspect CI, correct issues, archive results. E12 integrated review remains stop gate. No graphics.

## Historical record
# Project state — 2026-12-13

E10 complete: strict CI 49054285491 at 73f8ff7c4bf82dcc5d4c48585f43ada27476b2c1 passed host and pinned Nix (52 core tests + 3 integration tests each), all 32 rows repeated identically and exact cross-toolchain match. Evidence docs/E10_EVIDENCE.json. Conditional service-business recovery works when demand signal exists and lender funds are available; 365d normal reserves after temporary export/credit closure: service shifts48→355, food1196→2114, unmet994→76, jobless510→51, loan repaid. Zero initial service cash normal reserves: shifts0→365, food1152→2190, jobless536→0, repaid. Low reserves improvements smaller; 365d normal low-reserve default leaves40 principal after38 missed payments; supply shock default leaves
