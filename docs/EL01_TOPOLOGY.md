# EL01 — Electrical topology

Candidate inventory binds typed buses, generation/import sources, lines, transformers, storage, protection and building electricity ports to the P01 physical sites. Voltage is in volts, power in watts, energy capacity in watt-hours, line resistance in milliohms and storage efficiency in permille. All values are provisional fixture assumptions.

Validate stable positive IDs, bounded collections, physical site and bus references, line voltage compatibility, transformer voltage change, equipment capacities, protection targets and exactly one binding per electricity port. Non-electric ports are rejected. Disconnected networks are valid and connectivity queries report islands. Canonical inventory bytes are sorted by ID. This slice supplies no energy and changes no prior world snapshots.

Acceptance includes invalid and reordered inventories, island tests, 24 matched seed/reserve/horizon/shock cases and prior physical save/replay. Strict CI 51209616284 passed on host/Nix; see EL01_EVIDENCE.json. EL02 adds energy dispatch and storage accounting.
