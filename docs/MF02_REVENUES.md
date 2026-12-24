# MF02 Revenues and obligations

The simulation supplies authorized tax, fee and grant assessments, their payer, destination fund, amount and due tick. Collection transfers existing cash through the economy and records municipal revenue. Partial collections leave an outstanding receivable. Amounts become overdue after their due tick.

Scheduled obligations carry a creditor, fund, amount and due tick. Accrual is explicit at or after the due tick. Payments require an accrued obligation and sufficient cash in its designated fund. Partial payments leave the remaining liability outstanding.

The book owns a copy of the opening municipal state. Use its resulting municipal economy for subsequent integration. Snapshots replay the supplied schedule and events. Collection is recorded on a cash basis. Appropriations and budget approval remain for MF03.

The test covers early collection rejection, partial collection, arrears, scheduled accrual, partial payment, conservation and replay.
