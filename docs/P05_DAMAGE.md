# P05 — Asset condition, damage and deterioration

## Bounded design

Introduce ORDPHY05, preserving all ORDPHY01–04 and ORDSOC06 semantics. A finite condition register binds stable physical asset identities to existing buildings and road edges (typed disjoint IDs). Include inert utility ports only as existing reference points; do not claim that electricity or plumbing services exist. Reserved undeveloped parcels are not constructed infrastructure. No autonomous crime, mortality, demolition, monetary feedback, repair labor or new accounts in this package.

Each maintained asset begins at condition 1000 (integer permille); condition zero is failed, 1–499 impaired, 500–1000 operational. Thresholds and rates are provisional fixture policy, not physical calibration. Use deterministic daily wear of one unit for buildings and two for roads, independent of seed, with saturation at zero. Advance only after successful existing economic/social input, using the accepted day delta; no wear on other inputs. Chunked advances must equal daily advances. No spontaneous recovery. Persist condition, explicit incident sequence and day; do not synthesize extra resource consumption or affect prior simulation routines.

Add an explicit typed synthetic damage command with known target, positive loss bounded to 1000, stable positive incident ID and provenance (synthetic test/admin only, no criminal attribution). Reject duplicate/nonmonotonic IDs, unknown targets, invalid loss and excess event capacity atomically. Record actual saturated loss and before/after condition, day and target. No repair/reset command in P05. Bound the incident ledger at 1024; reject further events rather than silently deleting provenance. Validate canonical records against existing fixture and chronological incident history; prefer replay reconstruction from initial condition, day and explicit damage events, with checked arithmetic and bounded memory. Ensure save bytes are canonical, strict length/ID/enum validation and no trailing data. Existing ORDPHY04 remains an immutable graph, while P05 provides a derived closure mask of failed road edges. Impaired roads are reported but retain original traversal costs in P05. Failed buildings are reported unavailable for new physical service feasibility queries, not evicting residents or modifying economic production. Explicitly distinguish these read-only physical feasibility results from the unchanged social/economic model.

## Acceptance

- Complete stable register, deterministic wear, damage saturation, operational/impaired/failed thresholds, no resurrection, and precise bounded incident provenance. Tests for unknown targets, invalid magnitude, duplicate IDs, overflow/capacity, invalid inputs and atomic rejection.
- Test road closure detour and isolated approach, unavailable building and condition queries; unchanged P04 road geometry and original routes when unmasked.
- Compare daily vs chunked advancement and midpoint/final save restore; malformed and noncanonical P05 saves rejected. Prior ORDPHY01–04 envelopes still decode identically. Preserve exact inner social/economic and earlier physical state.
- 24 repeated matched 90/365-day normal/shock scenarios across three seeds and two reserves; include controlled damage, closure and incident evidence, no actual repair. Strict host/pinned Nix CI including all E/H/P regressions, archive evidence before P06.
- P06 may add explicit work orders, repair labor, travel and materials; no repair until that package. P07 mandatory owner gate.

Candidate implemented: ORDPHY05 stores u64 inner length, canonical ORDSOC06, u16 incident count and fixed 27-byte records (id, day, target tag, target ID, requested loss). Condition and actual incident losses reconstructed by deterministic replay; provenance implicit synthetic/admin. Strict CI 51199765155 passed; see P05_EVIDENCE.json.

Verified: strict CI 51199765155, 100 core + 3 integration tests per toolchain, 24 repeated identical rows on host and Nix. P06 active.
