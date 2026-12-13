# H01 — Persistent individuals

## Candidate implementation

The H01 social wrapper owns an unchanged ORDE0010 RegionalEconomy and three provisional resident records, one per existing representative household/worker. ResidentId is distinct from AccountId; the fixed one-to-one mapping uses the established household IDs. No institutional account is automatically a person. The owner-authorized small cast does not commit a final population.

Each resident has immutable seed-derived dispositions (sociability, routine preference, risk aversion, stress sensitivity) and initial psychology (stress, perceived security, belonging, energy, optimism). All scores are integer 0..100 through a private bounded Score constructor. Independent domain-separated deterministic draws use the existing kernel mixer. Initial stress and other state values are synthetic, nonclinical and independent of initial account cash. H02 will add economic experience and dynamics; H01 deliberately does not invent that behavior.

SocialWorld delegates validated economic inputs to the unchanged engine; the administrative own-household view links the resident ID to the authoritative cumulative household statistics and current employment, without giving agents an omniscient ledger API. The separate ORDSOC01 snapshot envelope contains magic, seed and the canonical economic snapshot; immutable resident records are regenerated exactly from the seed and stable mapping on restore. Later mutable psychology must version the envelope and persist or reconstruct every state transition. Reject invalid envelope or non-ORDE0010 inner policy; do not accept noncanonical snapshots. No changes to ORDE0005–0010.

## Gates

- Identity and scores reproducible for equal seed; distinct dispositions in tested seeds; stable mappings and bounds; no duplicate resident IDs.
- Compare 3 seeds (0, 1, 42), 2 reserve levels (1500, 20000), 2 horizons (90, 365) in 12 cases with the same 30-day supply interruption. Compare exact full economic state against unwrapped ORDE0010 at each daily step; verify resident identity, immutable scores, midpoint restore, final restore and continuation.
- Rejected economic inputs leave wrapper byte-identical; malformed/legacy inner envelopes rejected.
- Strict CI repeats deterministic H01 rows; compare exact host and pinned Nix rows before H02. Existing E01–E12 gates remain enabled.

Status: candidate, runtime verification pending.

## Verified result

[Strict CI #73](https://github.com/sguzman/ordina/actions/runs/49062013587) at 1c09e545a5bb67beccba3bb7a8dd18aa52979b7a passed host and pinned Nix (60 core and 3 integration tests each). All 12 rows repeated byte-identically and matched across toolchains. Exact daily economic equality, fixed identities, bounded attributes, invalid input rejection and midpoint/final restore verified. [Evidence](H01_EVIDENCE.json). H01 complete; psychology intentionally static.
