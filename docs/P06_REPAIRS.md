# P06 — Work orders and repairs

## Scope

Add a bounded administrative repair layer over P05, preserving all prior envelopes and the inner social/economic simulation. No autonomous policing, financial transfers, power or water simulation. Detection is explicit reporting of known condition deficits. Reports do not create workers or materials.

## Design

Use a finite fixture of qualified crews, each with a fixed depot, daily work-time budget and skill for building or road repairs. Separate stocks of building and road materials are finite and never replenished implicitly. A report creates one open order per damaged target, recording its observed condition and day. An explicit assignment requires an idle qualified crew, an accessible route over currently available roads, and sufficient free material. Reserve material on assignment, consume it only on completion, and release it on cancellation. Travel consumes the same daily budget as labor. Labor cannot begin before arrival. A repair requires a fixed bounded amount of qualified labor and material based on the reported deficit. Completion restores only the reserved repair amount, capped at 1000. Existing damage and wear remain in effect. Work cannot resurrect an asset without actual completion. Provide deterministic order processing and explicit rejection without mutation.

Persist a new versioned envelope and a bounded chronological journal sufficient to replay damage, reports, assignments and cancellations with the day clock. Restore validates identities, chronology, resource conservation and canonical bytes. Preserve prior physical versions unchanged. Test time chunking, save/resume, finite budgets, qualifications, inaccessible routes, stock shortages and delayed completion. No silent changes to monetary accounts or social trajectories.

## Acceptance

Run matched 90/365-day normal and damage scenarios across three seeds and two reserves. Compare prior social/economic state exactly, verify repair material and labor conservation, explicit bottlenecks and replay, and archive strict host and pinned Nix evidence before P07. P07 remains the mandatory owner stop gate.
