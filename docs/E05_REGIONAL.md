# E05 — Regional economy and public market reporting

ORDE0005 versioned RegionalEconomy successor of E04; older fixtures unchanged. One finite regional counterparty, no claim of real geographic or macroeconomic calibration. Prior household, credit, labor and retail decisions remain. Four independent scenario controls: daily upstream arrival capacity 0..12 raw units (warehouse max12; no destruction of existing stock); goods export demand per commodity 0..6, service export demand 0..12; credit access boolean (applies to new loans, existing debts unchanged); inherited input price 1..1000. Defaults 12,3,6,true,1 respectively. Demand is a synthetic daily order cap; unfulfilled portion does not become backlog. No separate shipping delay, supplier diversification, or second currency. Controls are applied before next daily step and never directly assign employment, wealth, or prices beyond inherited pricing rule.

Daily actual import is limited by arrival capacity and warehouse space. Exports occur through same C02 purchase and explicit inventory sink, constrained by regional cash and firm stock. Each commodity records requested and fulfilled plus unfulfilled quantity, including zero orders. Regional cash reconciliation: initial cash + actual receipts from journal = final cash + actual payments; requested = fulfilled + unfulfilled per commodity. Previous physical/wage/household/bill/credit invariants remain. No cash creation. Lender separate from regional counterparty.

Public market reporting: end of each day emit dedicated public observation summarizing actual raw arrivals and export requests/fulfilled, opening shop shelf stock and posted prices for that day. A stylized market association is assumed to publish these aggregates. Bulletin projection whitelists only that event type with evidence ID, observed day and published day, as-of filtering, no private journal, loans, household balances, individual jobs, or exogenous control events. Opening stock is explicitly not end-of-day stock. IDs refer to privileged event log for debugging; gaps can leak activity volume if exposed and should be remapped for final player UI. Regional aggregate report has no direct private causal inspector yet; debug event sequence separate. No audio or UI. Data available only after completed day, not predictions.

Matched 90-day baseline; supply interruption days31–60 (arrival capacity0, then12); export demand collapse days31–60 (goods/services0, then3/6); matched input cost shock8 days31–60 with credit open or closed, then price1/access restored. Compare distinct causal paths, not guarantee recovery. 88-byte genesis header and 24-byte canonical records retained with new magic and new control tags. No migration; previous scenarios reproducible. Four unit tests plus CLI regression checks; actual results pending CI.

```sh
nix develop --command cargo run --locked -p ordina-cli -- regional-scenario supply 90
nix develop --command cargo run --locked -p ordina-cli -- regional-scenario demand 90
nix develop --command cargo run --locked -p ordina-cli -- regional-scenario credit-open 90
nix develop --command cargo run --locked -p ordina-cli -- regional-scenario credit-closed 90
nix develop --command bash scripts/check.sh
```
