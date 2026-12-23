# WA02 water supply

Supply tracks finite raw source stocks, abstract quality, treatment acceptance and recovery, and potable tank volumes. A step processes at most one source and releases from at most one tank, in that order. Intervals span 1–24 hours. Source yield and treatment throughput bound raw input.

Recovery is expressed in permille and rounds down to whole liters per step. Treatment loss leaves the modeled inventory explicitly. Tank overflow, insufficient stock, unsupported quality and invalid paths reject the entire step. Released potable water is recorded at a pump or junction boundary.

The versioned ORDWSU02 snapshot binds the topology and opening inventory and replays a bounded journal. The balance compares opening raw and potable stock with remaining stock, treatment losses and releases.

Pipe capacity, pressure, leakage and pump electricity are scheduled for WA03 and WA04. Quality classes are abstract simulation rules. Release represents a handoff, with no distribution delivery or pump energy claim.
