# Physical Fabric — P01–P07

Owner approved the proposed simulation-only roadmap on 2026-12-13 after completion of C13 H01–H07. Existing C09 maintenance/mobility, C11 zoning/governance and related domain entries remain intact. This cross-domain bounded tranche supplies physical foundations; P07 is the next mandatory owner gate. No graphics, playable client, final map, demographic expansion or release.

| ID | Work | Acceptance gate |
|---|---|---|
| P01 | Parcels, spatial topology and persistent asset identities | Typed stable IDs, bounded nonoverlapping integer-metre parcels, deterministic containment/adjacency, asset anchors and existing household/business bindings; versioned replay, invalid input rejection, exact social/economic transparency. |
| P02 | Ownership, zoning and municipal ordinances | Distinguish legal owner, permitted use, actual use and occupancy; deterministic policy/permit evaluation and rejection, trace reasons. No automatic land sale or new tax without separate authorization. |
| P03 | Buildings, occupancy and utility connection points | Persistent structures, capacity, access points, household/business site bindings and inert typed electricity/water/sewer ports; reject invalid occupancy and connections. No power or hydraulic solver yet. |
| P04 | Roads, accessibility and transportation constraints | Finite graph, deterministic route costs and connectivity, mobility and delivery constraints with explicit time and boundaries; no new economic feedback in this tranche. |
| P05 | Asset condition, damage and deterioration | Bounded asset condition, deterministic wear and explicit synthetic damage events; service availability, incident provenance, no resurrection of assets or fabricated resources. No autonomous crime or death. |
| P06 | Work orders, repair labor and material requirements | Detection/reporting, assignments, finite qualified work time, travel/material reservations and repair completion; explicit resource conservation and delayed restoration. Keep repair resources separately accounted for; no silent insertion into prior monetary model. |
| P07 | Integrated physical simulation review | Matched 90/365-day cases, damage, repair bottlenecks, access/zoning and replay; prior C13/economic regression; exact host/Nix evidence, limitations and owner stop gate. |

## Subsequent directions (proposed, not authorized for implementation)

- Electrical Fabric (S16/S09): generation/imports and fuel/storage, network-level energy and power balance, distribution, transformers and protection, voltage/current/resistance/losses at an explicitly chosen fidelity, devices and motor/pump loads, tariffs and service policies, finite lineworker repair and material logistics. No real-world electrical safety certification claim.
- Water Fabric (C10/S11/S16): mass balance, source/treatment/storage, pipe capacity and pressure/elevation, valves/leaks/pumps and electricity coupling, indoor plumbing fixtures, wastewater, drainage and weather. Model safe/unsafe service abstractly; no real engineering certification.
- Civic Justice (C14/S13): small closed community; nonfatal mischief/damage/theft/trespass/fighting as candidates, no mortality by default pending owner decision. Witness-based evidence and persistent wanted cases, rumors distinct from proof, finite police and jail capacity, due process, proportional fines or jail with possible restitution, time advances during detention, legal discharge distinct from fading personal distrust. Reintegration is the intended norm; no permanent exile or magically omniscient police. Actual sanctions, municipal accounts, asset repair and service interdependence require later bounded authorization.
- Municipal finance and logistics: preserve prior economy as authoritative; introduce accounts, flows, staffing and infrastructure dependencies only in separately approved integrated slices with balance and matched regression tests.

## Architecture

PhysicalWorld wraps ORDSOC06 (which wraps ORDE0010), with new explicit physical version envelopes. Existing versions stay valid and unchanged. P01 is a fixed, small, versioned fixture independent of seed, not final geography. The administrative topology is not automatically agent knowledge. No economic policy, social policy, population, generated media or physical feedback is changed in P01. Future physical changes must be validated and versioned; preserve earlier envelope semantics.

Status: P01–P07 complete and verified. Mandatory owner stop gate reached.

P01 complete — strict CI 49139426695; P02 active, [bounded design](P02_ZONING.md).

P02 complete — strict CI 49140790933; P03 active, [bounded design](P03_BUILDINGS.md).

P03 complete — strict CI 49147212315; P04 active, [bounded design](P04_ROADS.md).

P04 complete — strict CI 49150079340; P05 active, [bounded design](P05_DAMAGE.md).

P05 complete — strict CI 51199765155; [evidence](P05_EVIDENCE.json). P06 active.

P06 complete — strict CI 51203045478; [evidence](P06_EVIDENCE.json). P07 active, mandatory owner stop gate.

P07 complete — strict CI 51204729632; [evidence](P07_EVIDENCE.json). Stop here for owner review. Subsequent directions require separate authorization.
