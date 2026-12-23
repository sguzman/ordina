# Decision ledger

| ID | Decision | Status |
|---|---|---|
| D01 | Tiny modern settlement, bounded playable geography | Owner direction |
| D02 | Complex autonomous systems, simple citizen gameplay | Owner direction |
| D03 | Low-poly 3D, simulation fidelity prioritized | Owner direction |
| D04 | Radio/podcast/TV as domain-specific observation | Owner direction |
| D05 | Buy milk as the first experimental premise | Working premise |
| D06 | Final set of systems remains open | Owner direction |
| D07 | Rust-first deterministic headless core, Nix, locked dependencies | Provisional engineering choice |
| D08 | C01–C06 first slice before renderer; owner review at C06 | Proposed execution plan |
| D09 | Country, culture, geography, population, currency, camera, final story | Reserved |
| D10 | Renderer, physics engine, art pipeline and audio tooling | Deferred until a concrete test |
| D11 | License, distribution, monetization and public release | Reserved |
| D12 | Reuse upstream components with recorded provenance; no wholesale project ports by default | Provisional engineering choice |

Do not mistake a fixture for a worldbuilding decision. Log changes with rationale, alternatives, evidence, owner authorization when necessary and superseded decisions.

## C06 stop gate (2026-12-12)
Initial headless tranche verified by strict CI 49019305216. No final renderer, camera, setting, currency, culture, population, license or release decision. C07–C17 remain candidates. Recommended next decision: authorize C07/C08 bounded client experiments, choose different campaign, or park. No downstream execution until owner approval.

## D13 — Economic depth before graphics (owner direction, 2026-12-12)
Owner selected economic simulation depth before human QA and delegated campaign selection/order. E01–E06 authorized as bounded headless tranche; C07/C08 deferred. Preserve earlier verified fixture and Rust/Nix workflow. No graphics, final worldbuilding, release or other domains approved. E06 consolidated automated review is next stop gate. Detailed ordering and gates are provisional engineering decisions within delegated scope.

## D14 — Economic resilience before graphics (owner direction, 2026-12-12)
Owner authorized the next bounded economic tranche. E07–E12 selected under delegated engineering scope; E12 next stop gate. E06 exact semantics and prior evidence remain immutable; new behavior must be versioned. No final worldbuilding, release or graphics authorization.

## D16 — Infrastructure and civic sequence (owner direction, 2026-12-22)
Owner authorized Electrical Fabric, Water Fabric, Civic Justice, then Municipal Finance and Logistics. Execute the bounded slices in [INFRASTRUCTURE_ROADMAP.md](INFRASTRUCTURE_ROADMAP.md). Final worldbuilding, graphics and release remain reserved.
