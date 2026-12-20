<!-- Src Reconciliation Discrepancies module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named discrepancies module interfaces, including `allocation_difference.rs`, `currency_difference.rs`, `duplicate_transaction.rs`, `missing_credit_note.rs`, `missing_invoice.rs`, `missing_payment.rs`, `timing_difference.rs`, `unexplained_difference.rs`. The pinned owner design declares `src/reconciliation/discrepancies/mod.rs` at line 1891.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Expose declared child interfaces: `allocation_difference.rs`, `currency_difference.rs`, `duplicate_transaction.rs`, `missing_credit_note.rs`, `missing_invoice.rs`, `missing_payment.rs`, `timing_difference.rs`, `unexplained_difference.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `allocation_difference.rs`, `currency_difference.rs`, `duplicate_transaction.rs`, `missing_credit_note.rs`, `missing_invoice.rs`, `missing_payment.rs`, `timing_difference.rs`, `unexplained_difference.rs`. Importing the group dispatches no work.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Src Reconciliation Discrepancies module boundary
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation / discrepancies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. In a synthetic composition fixture, import each previously qualified child (`allocation_difference.rs`, `currency_difference.rs`, `duplicate_transaction.rs`, `missing_credit_note.rs`, `missing_invoice.rs`, `missing_payment.rs`, `timing_difference.rs`, `unexplained_difference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
