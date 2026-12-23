# WA07 water operations

Water faults isolate pipes or plant connections immediately. Reporting makes a job eligible for dispatch. One crew per skill can work on a reachable job, with priorities breaking ties by target ID. Dispatch reserves finite parts. Travel and labor consume interval time before restoration releases the crew and consumes the reserved parts. Closed roads are explicit dispatch inputs.

Water distribution can use fixture priorities. Billing applies these priorities and maintenance isolation to the distribution request. Metering charges accepted indoor potable intake at a fixed rate per thousand liters, rounded once per account and period. Payments transfer existing cash through the economy ledger and settle oldest invoices first. Duplicate payment IDs are idempotent.

Maintenance and billing snapshots replay bounded command histories from their opening configurations. The model uses provisional crew skills, repair costs and tariff rates. Billing has an explicitly funded ledger. Plant isolation must also be applied at supply and sewer handoffs by the caller. Water service has no automatic nonpayment cutoff.
