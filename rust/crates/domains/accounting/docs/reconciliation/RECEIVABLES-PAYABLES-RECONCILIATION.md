# Receivables Payables Reconciliation

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 1,100 characters of each named source, not full bodies. Proposed corrections require upstream contract and test verification. No code changed. Preserve historical outputs using versioned migration; never duplicate common, calculations, ledger or domain authority.

| Source | Reconciliation requirement | Acceptance test |
|---|---|---|
| `aged_payables.rs` | Preserve as-of settlement, credits and unreadable dates; consume authoritative payable facts. | Explicit settlement and residual reconcile to ledger. |
| `aged_receivables.rs` | Preserve due-date ageing, credits and receipt matching; consume receivable facts. | Partial receipt and overpayment remain visible. |
| `ageing.rs` | Replace fixed bands with versioned policy; reuse common dates. | Custom bands cover every overdue day exactly once. |
| `bad_debts.rs` | Preserve write-off and reversal; use obligation identity rather than debtor/day alone. | Two distinct debts on same day remain distinct; retry is idempotent. |
| `doubtful_debts.rs` | Preserve allowance delta separate from write-off; consume authoritative impairment estimates. | Increase and decrease reconcile without extinguishing debt. |
