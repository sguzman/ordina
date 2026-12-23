# P07 — Integrated physical review

## Scope and method

Review the approved P01–P06 physical layers at the mandatory owner stop gate. No new simulation policy or graphical client is introduced. Compare 90 and 365 days, seeds 0/1/42, and regional reserves 1500/20000. Run four controlled cases: normal wear, corridor and building damage without repair, the same damage with finite assigned repairs, and a failed shop approach with no accessible route. Damage cases also receive the same economic supply controls. This gives 48 cases per run.

Check exact prior social/economic state against a P05 world with identical external inputs, unchanged land and road registers, legal title and zoning rejections, masked route feasibility, shop availability, labor and material conservation, and midpoint/final save replay. Repeat output on host and pinned Nix. The existing strict check also runs the E/H/P regression suites.

## Interpretation and limits

The fixture uses provisional geometry, wear rates, speeds, staffing and material units. Repair costs are separately accounted physical quantities and have no monetary transfers. Reports and assignments are explicit administrative inputs. A route describes geometric access and does not itself grant land-use permission or guarantee building service. No electricity, water, traffic congestion, autonomous crime, mortality, new population or final map is modeled. Evidence covers the controlled fixture and bounded horizon.

## Owner stop gate

After strict verification, archive the exact commit, CI jobs and matching rows. Stop the physical tranche at P07. Electrical Fabric, Water Fabric, Civic Justice and municipal finance/logistics remain proposals requiring separate owner authorization. No further implementation is authorized by this review.

## Verified results

Strict CI [51204729632](https://github.com/sguzman/ordina/actions/runs/51204729632) passed for commit 9913569f2c9b13bf3473a9b5eff3dfb9f4172896. Both jobs passed 105 core and 3 integration tests. All 48 repeated rows matched across host and Nix; see [P07_EVIDENCE.json](P07_EVIDENCE.json).

| Case | Walking route | Shop available | Completed / pending |
|---|---|---|---|
| Normal | 380 m | Yes | 0 / 0 |
| Damage | 680 m | No | 0 / 0 |
| Repair | 380 m | Yes | 2 / 1 |
| Isolated | No route | No | 0 / 2 |

The repair case used 10 building and 10 road material units and 120000 labor seconds. One building order remained unassigned for lack of materials. The isolated case rejected assignment to the inaccessible building. Title and zoning checks, prior social/economic equality, resource balances and replay passed in every case.

Owner review is required before any further tranche. No subsequent implementation has been authorized.
