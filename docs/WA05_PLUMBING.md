# WA05 building plumbing

Each building fixture has finite potable and wastewater storage, a return fraction and explicit repair requirements. WA03 delivery can be converted to incoming liters using Plumbing::incoming. Intake beyond storage capacity or during interruption or contamination is reported as refused. The upstream caller must reconcile refused water.

Each interval applies incidents, then repairs in fixture ID order, then intake, use and sewer handoff. Repairs require finite spare parts and an interval labor budget. Repairing a contaminated tank drains its contents to the wastewater account before fresh intake. Unmet demand, consumptive losses, sewer handoff and overflow are recorded separately.

The versioned typed snapshot binds topology, opening state, configuration and canonical request history. Restore replays and validates the bounded journal.

Repair is an atomic indoor task. Qualified crews, travel and infrastructure maintenance remain scheduled for WA07. Sewer acceptance is an explicit boundary pending WA06. Quality flags are abstract simulation state.
