# H07 — Integrated social review and owner gate

Final bounded C13 campaign. No new social or economic mechanics. Review ORDSOC01–06 and the retained ORDE0005–0010 economic regressions. Implement a single integrated matched matrix of 3 seeds × 2 reserves × 2 horizons × normal/shock × 6 social versions = 144 versioned rows. Each matched set uses identical config and input stream; compare full authoritative economy state and canonical economic bytes, applicable resident identities, H02 base psychology and memory, H03 routines, H04 network, H05 beliefs, H06 support and effective scores. Preserve version-specific snapshot magic and exact replay at midpoint/final; reject invalid snapshots and inputs atomically. Test chunked vs daily semantics (economic input log may differ, so distinguish trajectory from raw snapshot equality where appropriate). Check finite daily/cumulative time and valid identity/provenance, privacy boundaries and no material feedback. Report hardship/recovery, isolation, different reserve scenarios, testimony, support and bounded scores; use already verified controlled H05 misinformation and H06 consent/neutral/helpful fixtures, not autonomous falsehood or new mechanics. Include comparative runtime observations from strict CI logs, not a hardware benchmark or speed guarantee. Archive exact repeated rows and cross-toolchain agreement, summarize results and limitations in integrated review. Owner gate: stop after H07 evidence and closure; no further campaign without explicit authorization. No graphics, release, final roster or scope expansion.

Status: active — implementation and verification pending.

## Candidate review harness

Added test-only social::review with 144 versioned rows across six policies, daily full economy equality against ORDE0010, stable identity and disposition mapping, exact applicable earlier-layer equality, per-resident 24-hour totals and cumulative conservation, bounded stores/history and invalid inspector ID checks. Midpoint and final canonical snapshot replay, invalid magic/truncation/trailing bytes, and rejected input atomicity for each version. Separate chunked-vs-daily 30-day fixture compares events, economic stats, household stats and every social layer without asserting equal raw input logs. Rows include food, unmet meals, unemployment, base/effective stress, peak stress, social hours, contacts, testimony, support counts, days with nonzero adjustment, and snapshot length. Earlier controlled fixture tests remain mandatory. No production logic changes. Strict host/Nix and archive pending.

## Verified closure

Strict [CI #93](https://github.com/sguzman/ordina/actions/runs/49135508533) at `ed6097e9f5a05e2ac5f9fdd96c3a9d4ae9d46aee`: both host Rust and pinned Nix passed 80 core + 3 integration tests each. All 144 rows repeated exactly within each toolchain and match across toolchains. [Archived evidence](H07_EVIDENCE.json). Chunking across six versions, daily full economic and applicable earlier-layer equality, finite daily and cumulative time accounting, bounded histories and knowledge, identity mapping, midpoint/final replay, malformed envelopes and invalid-input atomicity passed. Prior E01–E12 and H01–H06 checks remained enabled, including controlled H05 rumor and H06 consent fixtures. The previous formatting-only failure (#92) was corrected. Observed complete core suite duration was 49.83 s host / 34.67 s Nix on separate CI runners; these are observations, not controlled hardware performance benchmarks. No production mechanics were introduced by H07.

### Representative annual results (seed 0, ORDSOC06)

| Metric | High reserves normal | High reserves shock | Low reserves normal | Low reserves shock |
|---|---:|---:|---:|---:|
| Food servings | 2190 | 2088 | 643 | 592 |
| Unmet food | 0 | 102 | 1547 | 1598 |
| Jobless person-days | 0 | 17 | 796 | 788 |
| Base stress at endpoint | 15/15/17 | 15/15/17 | 100/100/100 | 100/100/100 |
| Peak base stress | 26/36/24 | 100/100/100 | 100/100/100 | 100/100/100 |
| Accepted ordinary encounters | 363 | 324 | 120 | 74 |
| Received testimony | 623 | 542 | 187 | 97 |
| Support requests | 2 | 16 | 743 | 285 |
| Support offers | 2 | 9 | 28 | 31 |
| Accepted support | 2 | 9 | 19 | 20 |
| Helpful support | 1 | 7 | 13 | 12 |
| Days with any support adjustment | 5 | 26 | 52 | 52 |
| Snapshot bytes | 8864 | 8912 | 8864 | 8912 |

All four endpoints have effective stress equal to base stress; this does not negate transient relief. High-reserve shock recovers to the normal endpoint despite severe transient stress, whereas low-reserve cases saturate stress. Low-reserve shock has fewer jobless person-days than low-reserve normal despite worse food access; metrics need not be monotonic. Requests are repeated opportunities, not distinct residents. Ordinary contacts and support draw on finite social time, and reduced transmission under scarcity emerges from these constraints. No causal claim about real populations follows.

### Limitations and privacy review

- Three provisional residents bound to household accounts; no demographic calibration, spatial movement, clinical interpretation, or final roster. Synthetic score saturation and relationship saturation/decay limit differentiation.
- Work assignment is not proof of completed work. Daily schedules are hour budgets, not a clock-time schedule. Information topics are only dated missed meals and employment; bounded chronological eviction can erase firsthand knowledge.
- Normal scenarios contain no autonomous falsehood. Explicit misinformation is test-only; controlled fixtures validate relay, source attribution and firsthand precedence. No production rumor input API or save log for experimental injections.
- Support adjustments are synthetic and output-only; prior psychology, schedules, relationships, beliefs and economic decisions do not respond to them. Support cannot supply material goods, money or permanent recovery.
- Agent choice inputs use own state and attributed testimony or voluntary request signals. Privileged inspectors and private histories are not a public/diegetic interface. Evidence rows are developer diagnostics; no player-facing disclosure mechanism added. No security audit or formal proof of noninterference claimed.
- All six social envelopes and canonical economic trajectories preserved under identical inputs. Chunked versus daily checks distinguish physical trajectories from raw input-log equality. No graphics, release, new economy, external dependencies or owner-scope expansion.

**C13 complete. Mandatory owner-review stop gate reached.** Further work requires explicit authorization; do not automatically begin a new campaign.
