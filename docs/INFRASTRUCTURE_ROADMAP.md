# Infrastructure and civic systems roadmap

The owner authorized the following sequence after Physical Fabric P07 on 2026-12-22. Execute Electrical Fabric, Water Fabric, Civic Justice, then Municipal Finance and Logistics. The slices below are provisional engineering plans within that direction. Complete and verify each slice in order, archive evidence, and carry unfinished work forward in PROJECT_STATE.md. No additional owner approval is needed for routine work in this sequence. Stop for reserved decisions or work outside this scope.

## Shared contracts and verification

- Preserve existing ORDE0010, ORDSOC06 and ORDPHY01–06 behavior and snapshots. Add explicit versioned envelopes for active new state, stable typed IDs, bounded journals, canonical restore and atomic rejection.
- Use deterministic integer units and documented rounding, explicit clock/phase order and checked arithmetic. Never silently create energy, water, materials or money. Distinguish external boundary flows from internal transfers.
- Keep fixture assumptions provisional. Preserve existing residents, titles and spatial bindings. Administrative truth is distinct from agent observations and public reports.
- Run matched normal/shock cases at 90 and 365 days, seeds 0/1/42 and low/high reserves, plus focused edge cases. Compare prior layers exactly where coupling is disabled. Test chunking, save/resume, malformed saves, conservation and deterministic ordering.
- Run `bash scripts/check.sh` and `nix develop --command bash scripts/check.sh` in strict CI. Archive exact commit, run/job links, matching repeated rows and limitations. Track checks and blockers in PROJECT_STATE.md.
- No final geography, currency, legal jurisdiction, demographics, graphics, release or real-world engineering certification. No external spending or services.

## 1. Electrical Fabric — EL01–EL08

| Slice | Work | Acceptance |
|---|---|---|
| EL01 | Typed electrical assets and topology | Bind generators/import boundary, buses, transformers, lines, storage, protection and building ports to existing physical IDs. Validate endpoints, capacities, units, uniqueness and disconnected fixtures. Deterministic canonical register. |
| EL02 | Generation, imports and storage | Model finite fuel, generation limits, external import contracts, storage state of charge, charge/discharge efficiency and losses. Balance energy per interval; no energy creation. |
| EL03 | Distribution and power flow | Enforce line/transformer capacity, topology and losses. Choose and document a bounded approximation for voltage, current and resistance. Test islanding, overload, curtailment and conservation. |
| EL04 | Protection and outages | Model abstract trips, isolation and restoration with explicit causes and reset rules. Test faults and overloads without claiming engineering-grade safety. |
| EL05 | Building loads and service | Connect existing electricity ports to finite loads, including appliances, motors and future pump demand. Allocate shortage deterministically, distinguish available capacity from delivered energy, record unmet demand. |
| EL06 | Maintenance and logistics | Connect condition/work orders to qualified electrical crews, travel, materials, spares and delayed restoration. Preserve P06 stocks and finite time; no implicit resources. |
| EL07 | Tariffs and service policies | Specify billing periods, metering, tariff rules and service priorities. Add explicit account interfaces and balanced transfers only where modeled; handle arrears and disconnection with traceable policy. |
| EL08 | Integrated review | Compare normal, shortage, fault, repair and tariff cases. Verify energy and money balances, replay, physical access and prior economic/social regression. Archive host/Nix evidence and limitations. |

Dependencies run top to bottom. Water may consume measured pump load and delivered electricity after EL08. Later municipal funding must use explicit accounts and contracts.

## 2. Water Fabric — WA01–WA08

| Slice | Work | Acceptance |
|---|---|---|
| WA01 | Water topology and inventories | Bind sources, treatment, tanks, pipes, valves, pumps, building fixtures and sewer ports to physical IDs. Validate network and capacities. |
| WA02 | Sources and treatment | Track finite source yield, storage and treatment throughput, losses and abstract quality classes. Balance water mass and distinguish potable service from raw water. |
| WA03 | Distribution | Model bounded flow, elevation and pressure approximation, pipe limits, leaks and isolation. Test low pressure, bursts, closed valves and disconnected zones. |
| WA04 | Pump electricity coupling | Request power from EL05 and limit pumping by actual delivered energy. Account for energy and water in deterministic phase order. Test blackouts and recovery. |
| WA05 | Building plumbing | Track fixtures, finite indoor storage, demand, service interruptions and wastewater return. Test empty tanks, contamination flags and finite repairs. |
| WA06 | Sewer and drainage | Model wastewater conveyance, storage, overflow and storm runoff with explicit external weather inputs and mass balance. Avoid fabricated disposal. |
| WA07 | Maintenance and service policy | Add qualified crews, materials, reporting, repair and restoration, plus explicit metering and billing interfaces. Test scarce stock and service priorities. |
| WA08 | Integrated review | Match drought, leaks, pump outages, storms and recovery at both horizons. Verify water/energy balances, prior layers, replay and traceable service effects. Archive evidence. |

## 3. Civic Justice — CJ01–CJ08

| Slice | Work | Acceptance |
|---|---|---|
| CJ01 | Incidents and jurisdiction | Define bounded nonfatal mischief, damage, theft, trespass and fighting candidates. Stable incident IDs, property and time, lawful actions and explicit synthetic inputs. No mortality by default. |
| CJ02 | Witnesses and evidence | Record what each witness could observe, source provenance and uncertainty. Separate truth, testimony, rumor and verified evidence. No omniscient dispatch. |
| CJ03 | Reporting and cases | Model voluntary reports, duplicates, case lifecycle, evidence access and persistent wanted cases. Test delayed reporting and incomplete information. |
| CJ04 | Investigation and capacity | Allocate finite officer time, travel and case workload; enforce qualified tasks and evidence-based decisions. Test backlog and mistaken reports. |
| CJ05 | Due process | Model notice, review, adjudication and appeal with explicit thresholds and time. Reject unsupported sanctions; record reasons and preserve case history. |
| CJ06 | Sanctions and restitution | Model proportional fines, finite detention capacity and restitution through explicit balanced accounts. Time advances during detention. No permanent exile or automatic guilt. |
| CJ07 | Reintegration | Separate legal discharge from personal trust and gradual recovery. Test consent, social knowledge boundaries, repeat incidents and completed obligations. |
| CJ08 | Integrated review | Compare no incident, witnessed/unwitnessed, disputed and resolved cases. Verify evidence boundaries, capacity, accounting, replay and social/economic regressions. Archive evidence. |

## 4. Municipal Finance and Logistics — MF01–MF08

| Slice | Work | Acceptance |
|---|---|---|
| MF01 | Municipal accounts | Add explicit treasury, restricted funds, opening balances, liabilities and a balanced ledger. Preserve prior economic accounts and replay. |
| MF02 | Revenues and obligations | Model authorized taxes, fees, grants and scheduled obligations with collection, arrears and budget constraints. Avoid implicit money creation. |
| MF03 | Budget decisions | Model bounded appropriations, approval, competing priorities and expenditure limits. Distinguish budget authority from cash and actual payment. |
| MF04 | Procurement | Add supplier offers, finite inventories, tenders, contracts, delivery and payment conditions. Test delays, failed bids and cancellations. |
| MF05 | Staffing and works | Fund finite crews and materials for roads, power and water. Reserve, spend and release resources explicitly. Test unfunded versus funded work. |
| MF06 | Logistics | Connect delivery routes, vehicle time, capacity, inventories and external gateways. Trace bottlenecks to actual deliveries and service restoration. |
| MF07 | Governance and accountability | Record policy decisions, audit trails, competing requests and public summaries. Bound discretion and distinguish public evidence from private records. |
| MF08 | Integrated review | Match fiscal, supply and infrastructure shocks across all fabrics. Reconcile balances, capacity, material flows and replay; run prior E/H/P and new regressions. Archive evidence and report remaining limitations. |

## Completion checklist

- [x] EL01–EL08 verified and archived.
- [x] WA01–WA08 verified and archived.
- [ ] CJ01–CJ08 verified and archived.
- [ ] MF01–MF08 verified and archived.
- [ ] Final integrated results, reproducible commands and remaining limitations recorded in PROJECT_STATE.md.

The sequence ends at MF08. Proposed graphics, final worldbuilding, monetization and release remain outside this authorization.
