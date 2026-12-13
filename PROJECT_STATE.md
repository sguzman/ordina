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

E10 complete: strict CI 49054285491 at 73f8ff7c4bf82dcc5d4c48585f43ada27476b2c1 passed host and pinned Nix (52 core tests + 3 integration tests each), all 32 rows repeated identically and exact cross-toolchain match. Evidence docs/E10_EVIDENCE.json. Conditional service-business recovery works when demand signal exists and lender funds are available; 365d normal reserves after temporary export/credit closure: service shifts48→355, food1196→2114, unmet994→76, jobless510→51, loan repaid. Zero initial service cash normal reserves: shifts0→365, food1152→2190, jobless536→0, repaid. Low reserves improvements smaller; 365d normal low-reserve default leaves40 principal after38 missed payments; supply shock default leaves48+5. No universal or durable recovery claim.

Active E11 design: docs/E11_OBSERVABILITY.md. Read-only, evidence-linked causal traces; separate observed/mechanistic/counterfactual/unresolved; preserve ORDE0005–0009 and all E07–E10 evidence. E12 owner review stop gate. Implement E11 and strict CI; no graphics.

## Historical record
# Project state — 2026-12-12

E10 candidate: ORDE0009, separate one-time service debt48 + interest5, weekly installment8, default retained; funded current-day prospective demand, wage priority, shared lender liquidity and principal cap, producer priority, no unconditional rescue. 32 matched cases and direct loan gates/repayment/default tests, audit policy check, repeated evidence in strict CI. Candidate unverified. Inspect CI, correct any issues, archive actual rows and compare late-window recovery before E11. Prior ORDE0005–8 remain default/legacy. No graphics, E12 stop gate.

## Historical record
# Project state — 2026-12-12

E09 complete: strict CI 49048106940 at 32c03a7b8fadb6b9b6b910b7e88eaaef7f97d920 passed host and pinned Nix, 52 tests, all prior regressions and 24 repeated exact allocation rows. Evidence docs/E09_EVIDENCE.json. Annual normal active-player unmet [0,6,12] legacy, [6,6,6] phased/rotated; total food2172 all. Annual constrained active-player unmet [32,40,46], [39,39,40], [40,39,39], food2072 and jobless17 all. 90-day constrained active-player food422/422/425, player success6/6/5, annual all6. Main benefit from rounds/phase ordering; rotation marginal in tested cases. No general fairness claim.

Active E10 design: docs/E10_RECOVERY.md, inspect existing credit and design finite borrower-specific service restart with documented viable demand, shared lender, separate debt accounting and no unconditional rescue. Implementation pending. Preserve all prior versions/evidence, matched recovery experiments and strict CI before E11. E12 stop gate, no graphics or interim manual QA.

## Historical record
# Project state — 2026-12-12

E09 candidate implemented: legacy ORDE0005/6 preserved, phased fixed ORDE0007 and rotated ORDE0008 with recirculation, two food rounds, player atomic slot, fixed bill/service ordering after food. 24 matched cases, direct scarcity test, private allocation events and audit policy identity, replay and deterministic evidence in strict CI. Candidate not verified; inspect CI, resolve issues, archive actual distributional results and exact legacy evidence before E10. E12 stop gate, no graphics.

## Historical record
# Project state — 2026-12-12

E08 complete: strict CI 49034280626 at 73d653fecd9ea10f66a9898358683feb6d0f8629 passed host and pinned Nix, 50 tests, previous regressions and eight repeated exact policy case

Older project history is retained in Git commits and campaign evidence.
