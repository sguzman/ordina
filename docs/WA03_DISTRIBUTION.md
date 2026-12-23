# WA03 distribution

Potable distribution accepts finite source handoffs and pressure heads, fixture demand, closed valves and isolated pipes. It allocates in fixture and source ID order. Directed breadth-first routes use pipe ID order for ties. Shared pipe capacities and fixture ratings bound volume over each 1–24 hour interval.

The pressure approximation subtracts elevation changes and fixed conservative head loss per meter along each route. Every intermediate node must retain nonnegative head, and the fixture must meet the configured minimum. Per-pipe leakage rounds upward per allocation. The result records source use, pipe entries and losses, delivery and unmet demand.

This is a deterministic bounded approximation. It considers one route per source and fixture, so alternate routes may remain unused. Leakage follows allocated flow. A burst can be isolated through the explicit pipe set. Hydraulic transients and engineering certification are outside scope.

Source handoffs remain explicit. Pump electricity coupling is scheduled for WA04. Distribution is a stateless calculation over validated topology and settings.
