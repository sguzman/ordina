# C01 — deterministic kernel experiment

This is not a simulation of a hamlet yet. The clock counts abstract ticks, one SplitMix64 stream sample per tick, and the sample is a technical fixture. No physical time scale, economic model, entity IDs or scheduler selected. Tick overflow is rejected atomically. Fast advance is mathematically equivalent to repeated draws only in this empty kernel; replace with ordered domain transitions when C02 adds world state.

Snapshot v1 is exactly 32 bytes: ASCII ORDINA01 (8), seed (8 LE), tick (8 LE), stream state (8 LE). Reject bad length, magic and stream invariant. This is not a cryptographic integrity check. Future snapshots must version new state and explicitly reject or migrate old versions. CLI uses same-directory exclusive temporary file, file sync and rename; atomic replacement on Linux, no directory fsync / power-loss guarantee yet. No file/network dependence for core.

Nix pin reused from sguzman/nix-pilot (release-26.11, revision 8ffbc60b79e394393670d18a3c9a6b3d72aac6eb), Linux x86_64 and Rust 1.99 package set. No external Cargo dependency. Pin/build verification pending. CI has a host gate and Nix shell smoke; candidate formatting step must be removed before completion.

Run:
```sh
nix develop --command bash scripts/check.sh
nix develop --command cargo run --locked -p ordina-cli -- run 42 321 --save /tmp/ordina.save
nix develop --command cargo run --locked -p ordina-cli -- resume /tmp/ordina.save 679
```

Acceptance: same seed and tick produce exact state; chunked and resumed equal uninterrupted; malformed snapshot rejected; overflow atomic; CLI rejection leaves save untouched; strict formatting, Clippy, locked tests, actual Nix shell checked. Initial implementation pending CI.

First CI run 49006493438 passed host checks after formatting and locked Nix unit tests. Strict host and full Nix check script pending follow-up.

Final strict CI [49008016320](https://github.com/sguzman/ordina/actions/runs/49008016320) passed both complete check scripts, including pinned Nix. C01 complete. Atomic rename is not a power-loss durability guarantee. No economic state in v1.
