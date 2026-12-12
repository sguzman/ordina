# C02 — economic transaction spine

Provisional closed fixture: resident cash 100, shop cash 50, milk stocks 0 and 10. Integer minor units, no currency commitment. A transfer moves money; purchase moves cash in one direction and inventory in the other. One journal receipt represents balanced cash postings (debit source, credit destination in flow terminology, not full accrual double-entry accounting). No credit, debt, tax, spoilage, production, consumption, price formation or employment yet.

All validation and checked arithmetic precedes mutation. Positive amount/quantity/price, distinct existing accounts, registered commodity and sufficient balances required. Cash validation precedes stock validation; multiple failures report first according to documented ordering. A successful command ID is permanently bound to its exact payload; repeating it returns original receipt and does not mutate. Conflicting payload rejected. Failed IDs are not reserved and can be retried; no rejection event journal yet. Fresh commits are in nondecreasing tick order, insertion order breaks ties.

World envelope ORDW0002: 8-byte magic, 32-byte C01 kernel snapshot, then zero or more 64-byte successful-command records (eight little-endian u64: tick, ID, tag, source/buyer, destination/seller, commodity or zero, amount/quantity, unit price or zero). Genesis is the fixed C02 fixture implied by magic. Restore replays and validates each record, rejecting invalid order, future ticks, conflicts and duplicate commits. No checksum or malicious-tamper resistance; truncation at a valid record boundary is indistinguishable from a shorter valid history. Unbounded journal growth not yet optimized. C01 kernel-only format retained. Future versions must include configurable genesis and schedule/domain state, with explicit compatibility policy.

CLI fixture:
```sh
nix develop --command cargo run --locked -p ordina-cli -- economy-new 42 --save /tmp/ordina-e0
nix develop --command cargo run --locked -p ordina-cli -- economy-buy /tmp/ordina-e0 1 1 5 --save /tmp/ordina-e1
nix develop --command bash scripts/check.sh
```
Price is supplied by this experimental CLI, not a game-facing authority. C03 must obtain validated quotes from shop state. All CLI purchases occur at tick zero; core world time can advance independently. Initial CI pending.

Corrected CI [49011153917](https://github.com/sguzman/ordina/actions/runs/49011153917) passed both toolchains after candidate formatting, including C01 regressions and C02 CLI transaction replay/rejection checks. Strict formatting follow-up pending.

Final strict CI [49011777953](https://github.com/sguzman/ordina/actions/runs/49011777953) passed host and pinned Nix full checks. C02 complete; previous limitations remain. C03 will introduce authoritative price and supply conditions.
