# WA04 pump electricity coupling

The coupling validates the physical pump electricity port against an EL05 pump device. It processes optional water production on a copy, checks the tank-to-pump route and evaluates feasible WA03 delivery. The pump requests power through EL05 alongside other supplied electrical duties.

Delivered electricity bounds pumped liters using an explicit liters-per-kWh coefficient. Whole liters round down; productive energy rounds up to whole Wh. Remaining delivered pump energy is reported as unused. Only water actually entering distribution is debited from storage. Water and electrical protection changes commit together after validation.

The model uses a caller-supplied pump discharge head and a linear energy coefficient. EL05 duty quantization may request slightly more energy than the ideal amount reported by the coupling. Upstream pressure, pump curves and transient behavior remain outside this approximation. The caller supplies electrical offers and must account for them in generation dispatch.

Focused tests cover blackout, recovery and atomic rejection. The matched matrix varies electrical supply, efficiency and interval duration.
