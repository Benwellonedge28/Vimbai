<!-- Receivable Recognition Fact evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the receivable recognition fact contract for Receivables `accounting/facts`. The pinned owner design declares `src/accounting/facts/receivable_recognition_fact.rs` at line 1933.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Accounting owns what is recognized; durable posting is verified through Ledger Services. Matching totals alone cannot reconcile mislinked source entries. Read exact owner effects and preserve unresolved residuals without replacing history. Carry receivable recognition fact with the exact named accounting / facts record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified receivable facts and Accounting and Ledger Services evidence
   ↓
Receivable Recognition Fact evidence boundary
   ↓
reconciled recognition and source measurements
~~~

# Scalability

No semantic limit is imposed on eligible receivable recognition fact work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnreconciledSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `JournalIntentRef`, `PostingReceipt`, `OperationId`, `OpenItemId`, `Currency`, `Scope`, `SourceRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation. At the receivable recognition fact boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry receivable recognition fact with the exact named accounting / facts record, original scope and owner status. Compare the independent source result, not an inferred write.
