# Regression specifications 061 (unexecuted)

866. **Receipt-only customer credit 200** — Credit 200 visible even without invoice.
867. **Payment-only vendor advance 300** — Advance 300 visible without bill.
868. **Credit-only customer with settled invoice** — Debtor count zero; credit holder count one.
869. **Pending bill 500 without recognition evidence** — Operational view 500; committed liability not inferred.
870. **Committed bill 500 paid 200** — Outstanding 300.
871. **Different vendors with equal bill numbers** — No cross-vendor allocation.
872. **Different currencies with equal nominal amounts** — No implicit aggregation.
873. **Malformed stored amount** — Explicit incomplete/error outcome.
874. **Missing due date** — Disclose policy and basis.
875. **Due today** — Not overdue under existing policy.
876. **Late debt 500 plus advance 100 elsewhere** — Gross positions retained.
877. **Concurrent ageing reads** — Single snapshot watermark.
878. **Draft receipt 200 opening 1000** — Committed balance remains 1000.
879. **Commit receipt 200** — Balance 1200 with durable receipt.
880. **Entry creation fails** — No balance change.
881. **Unknown cash account** — Refuse or explicit unresolved outcome.
882. **Concurrent receipts 200 and 300** — Balance 1500, no lost update.
883. **Equivalent commit retry** — Original receipt, no duplicate movement.
884. **Void committed receipt 200** — Linked reversal, balance 1000.
885. **Repeat reversal** — Balance remains 1000.
886. **Post reversed entry** — Reject invalid transition.
887. **Foreign currency missing rate** — No implicit unit conversion.
888. **Caller forged posted_by** — Trusted actor evidence required.
889. **Historical cash discrepancy** — Report evidence; approved correction only.
