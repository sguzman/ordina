# Architecture proposal

Rust-first, headless authoritative simulation; Nix-managed reproducible toolchain, locked Cargo dependencies. These are provisional engineering choices. No renderer selected. Avoid a bespoke general game engine and avoid porting other projects wholesale. Evaluate reuse only against a concrete need and provenance.

## Layers
- Core: IDs, clock, deterministic seeded streams, authoritative world state, commands, validation, event IDs, snapshots and replay.
- Domain modules: own state/invariants; communicate through explicit typed contracts, commands and committed events. Prefer direct small interfaces before building a generic plugin framework.
- Scenario runner: fixtures, external boundary inputs, shock schedules, metrics, deterministic replay, save/load and counterfactual comparisons.
- Observation: read-only views, causal histories, authorized public facts vs private knowledge; media reports are attributed derived data, not truth-changing mutations.
- Interaction: player intents pass through the same rules as other residents where appropriate. Presentation never directly mutates stocks, balances or institutions.
- Thin 3D client: snapshots, interpolation, input, accessibility, sound, geometry; independent rendering and simulation clocks. Can be replaced without rewriting models.

## Determinism contract
Use ordered IDs/iteration and an explicit versioned scheduler, no wall-clock or hidden random source in domain transitions. Begin with a fixed simulation step and explicit phases; finer/coarser domain cadences only when justified. Document ordering and conflict policy. Integer minor units for money; physical units explicit, with tolerances for numerical approximations. Define replay equivalence within the pinned implementation first; cross-platform floating-point equivalence is not assumed. Commands are validated and atomic; rejected commands do not change domain state. Events contain tick, actor/subject, causes and outcome. Causal links represent model dependencies, not inferred real-world causation.

## Geography and scale
Detailed local residents, businesses, parcels and routes; aggregate regional/national forcing (wholesale prices, supply, laws, weather) with explicit sources/sinks and versioned scenario parameters. Do not simulate entire nations at citizen resolution. Physical interaction and social/economic evolution may have different time resolutions; benchmark before selecting final cadence.

## Persistence
Versioned snapshots include seed, random state, tick, ID allocator, pending commands/deliveries and domain states. Journal includes deterministic ordering and schema version; replay must match uninterrupted execution. Write atomically; reject incompatible versions explicitly until migration exists. Keep fixtures small and synthetic; no real-person private records. Save/resume tests before long runs. No service or network dependency for first slice.

## Research workflow
Each domain records intended behavior, assumptions, alternatives, units, data provenance, coupling, invariants, sensitivity and known failures. Add detail only if an observable causal behavior warrants it. Later choose fidelity vs compute cost based on measured scenarios, not speculative optimization.
