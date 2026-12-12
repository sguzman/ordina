# E07 — cash-flow diagnostics

Implement read-only reconciliation of an ordered pair of RegionalEconomy checkpoints. A window requires event and receipt prefix equality, balanced endpoints, correspondence of every successful trade event with its committed journal receipt, and opening + inflow = closing + outflow for each of eleven accounts. Failed trades are counted separately by exact rejection and never included in financial flows. Aggregate receipt amounts by purpose; expose regional net cash movement and retained provider cash through account-level rows. Household food and jobless-day deltas are outcomes, not proof of causation. Public media remains unchanged: these diagnostics contain private/debug information.

Compare 365-day normal and low-reserve idle cases and a subwindow restored from a checkpoint. Check exact replay, inconsistent endpoints rejection, and failed trade exclusion. Current scope diagnoses rather than changes the economic model; E08 addresses circulation only after this gate.

Implementation candidate and strict verification pending.
