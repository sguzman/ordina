# EL07 tariffs and service policies

## Provisional model

- A billing instance binds every electrical port to an explicit cash account and priority. Multiple ports may share an account. The utility has a separate account. Opening balances are supplied at genesis.
- Periods contain 1–24 hours. Intervals may not cross a boundary. Closing a full period creates invoices for delivered Wh aggregated by account. Unserved demand and network losses are not billed.
- Rates are minor currency units per kWh. The first threshold of Wh uses the base rate and remaining Wh uses the excess rate. The combined charge rounds upward once per account per period. Zero charges produce no invoice.
- Lower port priority values receive scarce supply first, with port ID breaking ties. Existing unprioritized service retains ascending port order. Disconnected demand is reported as unmet on the device report. Network flow describes eligible demand.
- At each period close, an unpaid invoice disconnects its account when the elapsed number of periods reaches the configured grace. Payments transfer cash through Economy and settle oldest invoices first. Partial payments leave remaining arrears. Clearing overdue balances restores eligibility on the next service interval. Payment IDs are idempotent and conflicting reuse is rejected.
- Service and protection changes commit only after metering succeeds. Invalid periods, readings, payments and arithmetic are rejected without partial mutation.

## Replay and boundaries

The EL07-1 canonical text snapshot includes tariff, port bindings, ratings, opening balances and ordered readings, closes and payments. Restore requires matching genesis and replays the bounded journal of at most 4096 events. Readings are validated against port ratings and disconnection policy during restore. The snapshot records metered results, not the underlying grid and protection history.

The cash ledger is explicitly funded for this billing instance. It uses the existing Economy transfer interface. Connecting it to the wider town economy and funding policy remains future integration work. Tariff rates, priorities and disconnection rules are provisional simulation assumptions. No real currency, jurisdiction, critical-service exemptions or engineering certification is defined.

## Verification

The matched tariff matrix exercises three rates, four supply levels and two grace periods. Focused tests cover settlement, disconnection, reconnection and replay. The strict check script repeats and compares all 24 evidence rows. EL08 will review integrated behavior and cross-layer regressions.
