# EL02 — Aggregate energy dispatch

Candidate models 1–24 hour intervals in integer Wh. One local generator consumes finite electrical-equivalent fuel, followed by capped imports and storage discharge. Unused local generation may charge storage at the declared efficiency. Charge losses are explicit; discharge is lossless in this approximation. Network constraints and losses follow in EL03. No tariff or social feedback is introduced.

Each interval balances generated + imported + discharged against served + charge input. Demand balances served + unmet. Storage and fuel are finite, with bounded canonical replay and atomic rejection. Strict CI 51213469700 passed on host/Nix; see EL02_EVIDENCE.json.
