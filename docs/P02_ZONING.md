# P02 — Ownership, zoning and municipal ordinances

## Bounded design
ORDPHY02 extends the immutable P01 fixture with a separately versioned legal land register. Preserve ORDPHY01 and ORDSOC06 semantics and all economic accounts, trajectories and social state. No cash transfer, valuation, rent, tax, actual building, construction, election, policing or physical utility operation is introduced.

Every parcel has exactly one typed legal title holder: an existing household/business account or the provisional municipal institution. Municipality is a legal entity, not a newly funded economic account. Fixture homes, shop and producer are assigned their corresponding account holders for this experiment; reserve sites and vacant parcels are municipally held. Do not infer ownership from occupancy or grant residents access to another household's property. Physical site anchor, legal title, authorized applicant, actual land use, permitted land uses and future occupancy are distinct concepts. P01 site roles are administrative anchors, not operating buildings.

Use explicit land-use categories Residential, Commercial, Production, Civic, Utility, Logistics, Vacant. Municipal jail reserve maps to Civic; water/power reserves to Utility. Distinguish existing use (including Vacant for reserved or undeveloped sites where appropriate) from designation of a proposed use. Each parcel has a deterministic zone with an explicit allowable-use table, including vacant holding. Reserve parcels may carry intended future designation without an active facility. No zoning change or title transfer in P02. Initial title and zone fixture assignments are synthetic legal design choices, not final worldbuilding.

Implement a read-only, total deterministic permit evaluation for a specified applicant, parcel and proposed use. Validate existing applicant identity and parcel, authority to apply (legal title holder only in this slice), permitted use, and whether requested use duplicates existing use. Distinguish allowed eligibility from actual issuance/development; no automatic permit, land-use mutation or construction. Return explicit typed denial/eligibility reasons and relevant ordinance identifier; use stable ordered precedence. Include a separately typed administrative audit of actual-use conformity, not an enforcement or punishment mechanism. No claim that zoning approval is a complete building permit. Actual occupancy and construction are P03 or later.

The ordinance register is immutable in ORDPHY02; restore canonical wrapper around ORDSOC06 and reconstruct exact P01 geometry plus legal register by version. Existing PhysicalWorld::new remains ORDPHY01; explicit opt-in constructor for P02. No arbitrary custom legal registers persisted until a later schema. Administrative inspection is not automatic knowledge of residents. No real jurisdiction's law is implied.

## Acceptance
- Every fixture parcel receives exactly one valid legal record; title holders use only existing accounts or typed municipality; reserve site designation and actual use distinguished; no inference of ownership from an arbitrary occupancy record.
- Exhaustive fixture parcel × known/unknown applicant × use matrix, stable reason precedence and ordinance provenance; distinguish unauthorized applicant, unknown parcel/applicant, prohibited use, already existing use and eligibility; no state mutation from decisions. Include permitted alternative use, forbidden industrial/residential mismatch and municipality-only sites.
- Canonical ordering, correct older/new snapshot magic and invalid envelope handling, rejected economic input atomicity.
- 24 exact repeated matched cases (3 seeds × 2 reserves × 90/365 days × normal/shock) compare full social/economic state, immutable topology and legal register, midpoint/final replay; report permit outcomes and counts without private resident records.
- Strict host and pinned Nix, all prior E/H/P tests, evidence archive before P03.

Status: active design; implementation pending.

## Candidate implementation

Twelve legal records: household parcels 1–3, shop 4, producer 8 have account title; seven remaining parcels have municipal title. Zones follow the site designation; parcels 5 and 11 are mixed residential/commercial/vacant. Existing use is residential/commercial/production for the five economic sites; all other sites remain vacant, including jail/power/water reservations. Four synthetic ordinances: 1 registry identity, 2 title authority, 3 allowed land use, 4 existing-use change. Decision precedence unknown parcel → unknown applicant → wrong title holder → prohibited use → already existing → eligible. Eligibility does not issue a permit. Eight applicants (six known, two unknown), fourteen parcel IDs including two invalid, seven uses = 784 decisions per exhaustive fixture, expected counts [112,168,420,58,12,14] in that order. Immutable version-specific register; no new economic account. Strict verification pending.

## Verified closure

Strict [CI #98](https://github.com/sguzman/ordina/actions/runs/49140790933) at 9f848012f9a9f055ddfbc4304fdbe70505126f0a: 88 core + 3 integration tests per toolchain, all 24 repeated rows byte-identical across host/Nix. [Evidence](P02_EVIDENCE.json). Exhaustive 784 combinations yield [112,168,420,58,12,14] for unknown parcel, unknown applicant, wrong title holder, prohibited use, already existing, eligible. All 12 parcels conform. Exact P01 and social/economic equivalence, versioned replay and invalid input atomicity passed. No title transfers, actual permit issuance or construction. P02 complete.
