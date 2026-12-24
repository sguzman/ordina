# CJ06 Sanctions and restitution

Supported proceedings permit explicitly supplied fines and restitution orders within a configured fine cap and stated loss. Payments debit the subject and credit the treasury and victim. Partial payments allocate fines first. Transfers validate balances and overflow before committing changes.

Custody allocations have finite capacity and a maximum duration. Advancing the simulation clock releases expired placements. A proceeding may receive one placement. The simulation supplies the duration and amount within these bounds.

The tests cover partial settlement, rejected self restitution, overpayment, replay, timed release and repeated placement. The model uses a supplied cap and leaves severity judgments to the simulation. The process is frozen when the ledger is created, so later appeal outcomes require a new integrated state.
