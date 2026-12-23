# EL03 — Radial distribution

The candidate provides a read-only radial network allocator. It rejects meshed networks and unsupported equipment, respects line and transformer capacity, and allocates by ascending port and source bus. Isolated loads remain unmet. Source offers are explicit interval Wh budgets, checked against installed capacity. They are not yet debited from EL02 fuel or storage.

For uniform interval power, line loss approximates I²R using nominal voltage and milliohms. Incremental losses use aggregate sending energy as a conservative proxy and round upward in Wh. Transformers are lossless. Opposing flows share absolute capacity. This is a bounded approximation, with no voltage-drop solution or reactive power. EL04 adds protection and outages; EL05 couples service and loads.

Tests cover capacity, losses, islanding, loops, invalid inputs and 24 matched interval cases. Strict CI 51216753965 passed on host/Nix; see EL03_EVIDENCE.json.
