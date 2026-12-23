# WA01 water topology

The provisional inventory binds raw sources, treatment, potable storage, electrically bound pumps, pipes, valves, building fixtures and wastewater outfalls to physical sites and ports.

Pipes are directed and carry a single medium. Treatment is the permitted raw-to-potable transition. Building inlet and sewer ports remain distinct. Each fixture binds one building's inlet and sewer. Pump electricity binds to an existing electrical port at the same site.

Capacities use integer liters per hour, storage uses liters and lengths use meters. Structural reachability accounts for normally closed and explicitly closed valves. Disconnected networks can be represented for later outage tests.

The Water inventory envelope uses the versioned magic ORDWAT01 and canonical sorted little-endian records. Restore validates physical bindings and rejects malformed or noncanonical data.

This slice establishes inventory only. Water movement, treatment, storage balances, pump energy consumption and sewer flow are scheduled for WA02–WA06. Fixture capacities and site assignments are provisional.
