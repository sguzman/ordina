# WA08 integrated water review

The matrix runs normal, drought, leak, pump outage and storm scenarios for 90 and 365 days, with seeds 0, 1 and 42 and cash reserves of 1,500 and 20,000. Daily intervals link finite raw supply, treatment, electrical pump delivery, prioritized distribution, indoor use, sewer and runoff, and metered payments. Leak and pump faults are reported and repaired using finite crew stock after the interruption.

Each interval checks water and electrical balance, sewer balance, material balance and cash conservation. Midpoint and final replay checks cover the stateful components. The prior-layer test compares physical and social results with the road-enabled baseline while water coupling is disabled.

The full matrix runs through scripts/check.sh. Evidence rows report actual service, unmet demand, overflow, rain, pump energy, payments and repairs.

## Limits

The simulation uses provisional rates and a combined sewer. Pump outages bypass pump service while treatment continues. Electricity offers and weather are explicit inputs. Physical and social behavior remains uncoupled from water. Billing uses an explicitly funded ledger. The review checks simulation consistency and does not certify engineering safety.
