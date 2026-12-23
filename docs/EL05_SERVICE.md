# EL05 — Building electricity service

Define bounded device inventories, port ratings, appliance, motor and pump loads. Interval duty is in permille, absent devices are off, and requested Wh rounds upward. Allocate through EL03 and EL04, then divide each port's delivered energy by ascending device ID. Trips affect the next interval. Invalid inputs leave protection unchanged.

Pump demand is explicit pending WA04. Supply budgets remain external offers; EL02 fuel/storage debiting and tariffs are not coupled here. Test shortage, faults, conservation, validation and protection replay across 24 cases. Strict CI 51227182922 passed on host/Nix; see EL05_EVIDENCE.json.
