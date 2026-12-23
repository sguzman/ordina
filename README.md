# Ordina

**A tiny playable world governed by enormous interconnected systems.**

Ordina is an experimental modern hamlet simulation experienced from the perspective of an ordinary resident. Walk, drive, talk, buy things, observe local institutions and occasionally meddle. The world continues without you. Our first working premise: buy milk.

The playable geography is deliberately small; regional and national systems may affect it through aggregate boundary conditions. Complexity belongs primarily to the simulation, not the controls. Stylized low-poly 3D is the presentation direction, not a requirement for the initial headless experiment.

## Start here
- [Design charter](docs/DESIGN.md)
- [Technical architecture](docs/ARCHITECTURE.md)
- [Systems registry](docs/SYSTEMS.md) and [machine-readable registry](docs/registry.json)
- [Campaign roadmap](docs/ROADMAP.md)
- [Economic depth tranche](docs/ECONOMIC_TRANCHE.md)
- [Infrastructure and civic systems roadmap](docs/INFRASTRUCTURE_ROADMAP.md)
- [Initial milk experiment](docs/FIRST_SLICE.md)
- [Model research and verification](docs/MODEL_PROTOCOL.md)
- [Decision ledger](docs/DECISIONS.md)
- [Current project state](PROJECT_STATE.md)
- [Contributor/agent instructions](AGENTS.md)

Status: C00–C06 verified; authorized E01–E06 economic depth tranche complete; owner review gate reached; graphics deferred; no playable game yet. No final system roster, country, camera, release date or license selected. No external assets included.

Full simulation check: `nix develop --command bash scripts/check.sh`. See [C01 kernel experiment](docs/C01_KERNEL.md).

Integrated experiment: `nix develop --command cargo run --locked -p ordina-cli -- integrated-review 42 shock` (or normal). See [C06 review](docs/C06_REVIEW.md).

Economic audit: `nix develop --command cargo run --locked -p ordina-cli -- economic-review`. See [final E06 review](docs/E06_REVIEW.md) and [132-case evidence](docs/E06_EVIDENCE.json). Owner authorized the infrastructure and civic sequence in the linked roadmap.
