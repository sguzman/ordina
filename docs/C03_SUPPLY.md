# C03 — milk supply chain experiment

Synthetic hours: day modulo 24, open 08–18 (closing exclusive). Configurable genesis contains three cash accounts and finite milk at shop/supplier; resident stock starts zero. Default cash 100/50/100 and stock 1/30. Shop's authoritative quote = current wholesale + 2 markup + 2 if stock <= 2. This is a toy scarcity rule, not validated economics. Aggregate market inputs set wholesale (1..1,000,000) and future order delay (1..720 hours). Initial wholesale 3, delay 4. Market changes do not reprice or reschedule existing orders. Explicit shop order decision; one outstanding order; delivery at due tick, payment and goods exchange atomically via C02. No reservation, shipment in transit, spoilage, autonomous restocking or production. Insufficient stock/funds at arrival rejects delivery. Global money and milk conserved including regional supplier; no untracked boundary sources/sinks. Regional supplier has finite stock; national input is an exogenous price/delay parameter, not simulated national production.

Events have monotone IDs, tick and up to two prior cause references (market, order, last stock change, quote). References are modeled dependencies, not exhaustive causality. Closed, funds, stock and pending-order refusals recorded without changing cash/goods. C03 inputs are explicit new actions, not retry-safe external command IDs; C02 committed receipt idempotence retained, C03 generates internal IDs. No game-facing transport retry protocol yet.

ORDS0003 replay envelope: magic, seven LE u64 (seed, five genesis fields, record count), then 24-byte input records (tag, a, b). Rebuild entire simulation including events, clock, pending order, price and ledger. Reject malformed sizes, invalid tags and control parameters. No cryptographic checksum or disk CLI save yet; C02 legacy formats remain separate. Replay cost grows with input count. Tests include pending-order resume. CLI matched scenario:
```sh
nix develop --command cargo run --locked -p ordina-cli -- milk-scenario normal
nix develop --command cargo run --locked -p ordina-cli -- milk-scenario shock
```
Expected (not yet verified): normal at hour 12 stock 5, quote 5; shock at hour 12 stock 0, quote 10; recovery at hour 20 stock 5, quote 5. Initial CI pending. C04 will add autonomous decisions, C05 public observation.

Initial [CI 49015053004](https://github.com/sguzman/ordina/actions/runs/49015053004) passed both toolchains after candidate formatting. Measured CLI outcomes match expected: hour 12 normal stock 5 quote 5, shock stock 0 quote 10; hour 20 recovery stock 5 quote 5. Strict formatting follow-up pending.

Final strict CI [49015274929](https://github.com/sguzman/ordina/actions/runs/49015274929) passed both host and pinned Nix full checks. C03 complete; previous limitations remain. C04 will add autonomous scheduled decisions and explicit consumption accounting.
