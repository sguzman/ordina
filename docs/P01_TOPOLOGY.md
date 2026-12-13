# P01 — Spatial foundation and persistent identities

A provisional 400 m × 300 m rectangular domain, 12 nonoverlapping half-open rectangular parcels (100 m × 100 m), 10 site anchors. IDs independent of RNG, immutable in ORDPHY01. Three household sites bind to the existing household accounts; shop and producer sites bind to existing accounts. Civic, electricity, water, logistics and jail sites are reserved anchors only, not operating buildings or institutions. Two vacant parcels. Layout is an engineering fixture, not a final map, and its anchors imply no legal ownership, zoning, road access or active utilities. Boundary is a domain for spatial queries, not a simulated escape or policing rule.

Coordinates in whole metres, unsigned and half-open: minimum included, maximum excluded. Rectangular adjacency requires positive shared boundary length, not corner contact. No automatic roads or permissions inferred from adjacency. Canonical ascending typed ParcelId/AssetId ordering. Validate positive IDs, unique IDs, nonempty boundary/rectangles, containment, no positive-area overlaps, existing parcel references and point anchors contained in referenced parcel. Multiple sites can share a parcel or location; future building/connection rules are separate. Bounds of 256 parcels and 256 assets per topology. A validated topology is read-only. Custom topologies are not saved or accepted by PhysicalWorld in P01; the immutable fixture is reconstructed from ORDPHY01 version. Subsequent mutable layout must use a new format.

ORDPHY01 wraps the exact canonical ORDSOC06 snapshot; restore rejects old inner social versions, malformed/trailing bytes and wrong magic. No physical inputs or new economic accounts. All accepted/rejected inputs delegate to the underlying social world; no physical feedback, no hidden new labor or material. Private administrative geometry queries; not agent-facing omniscient information.

Acceptance: geometry/ID/anchor validation, shared edge/corner and boundary tests, canonical order and stable site bindings; 24 repeated matched seed/reserve/90–365d normal/shock scenarios against ORDSOC06, full equality and exact snapshot wrapping, midpoint/final replay, invalid inputs and envelope checks. Strict host/pinned Nix and archived rows before P02.

Status: candidate implementation; strict CI pending.

## Verified closure

Strict [CI #96](https://github.com/sguzman/ordina/actions/runs/49139426695) at 9a0e41f8d02f832908b62b82af0d8383b2022fd7: 84 core + 3 integration tests per toolchain, 24 repeated rows byte-identical across host/Nix. [Evidence](P01_EVIDENCE.json). Geometry, stable IDs, anchor/account bindings, nonoverlap, boundary and shared-edge semantics, exact social state, midpoint/final replay and invalid input rejection passed. CI #95 failed formatting only; corrected. ORDPHY01 adds eight bytes to canonical ORDSOC06, reconstructs an immutable fixture. No legal title, actual buildings, roads or operational utilities inferred. P01 complete.
