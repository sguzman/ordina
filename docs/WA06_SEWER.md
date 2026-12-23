# WA06 sewer and drainage

Building sewer handoffs enter the wastewater network. Indoor overflow is recorded as surface spill. External rain depth in millimeters over configured catchment area produces liters of rainfall. The runoff fraction rounds down and the remainder is recorded as infiltration.

The combined network routes in node ID order using a shortest directed path, with pipe ID tie breaking. Shared pipe and outfall capacities constrain discharge. Closed valves and isolated pipes block routes. Undelivered volume stays in configured source storage up to capacity, then becomes explicit overflow. Discharge crosses the modeled boundary and makes no treatment claim.

The versioned typed snapshot replays the bounded request journal against the same topology and opening inventory. Balance checks reconcile building inflow, rain and opening storage with discharge, spill, infiltration and ending storage.

The model considers one route per source. Storm catchments connect to wastewater junctions as a provisional combined system. Surface spill and overflow leave the modeled network. Hydraulic transients, separate storm pipes and downstream treatment are outside this slice.
