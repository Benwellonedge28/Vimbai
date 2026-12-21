<!-- Src Reconciliation Discrepancies module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named discrepancies module interfaces, including `allocation_difference.rs`, `currency_difference.rs`, `discrepancy_evidence.rs`, `duplicate_posting.rs`, `ledger_services_binding.rs`, `missing_open_item.rs`, `missing_posting.rs`, `rounding_difference.rs`, `timing_difference.rs`. The pinned owner design declares `src/reconciliation/discrepancies/mod.rs` at line 2034.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Accounting owns what is recognized; durable posting is verified through Ledger Services. Matching totals alone cannot reconcile mislinked source entries. Read exact owner effects and preserve unresolved residuals without replacing history. Expose declared child interfaces: `allocation_difference.rs`, `currency_difference.rs`, `discrepancy_evidence.rs`, `duplicate_posting.rs`, `ledger_services_binding.rs`, `missing_open_item.rs`, `missing_posting.rs`, `rounding_difference.rs`, `timing_difference.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `allocation_difference.rs`, `currency_difference.rs`, `discrepancy_evidence.rs`, `duplicate_posting.rs`, `ledger_services_binding.rs`, `missing_open_item.rs`, `missing_posting.rs`, `rounding_difference.rs`, `timing_difference.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified receivable facts and Accounting and Ledger Services evidence
   ↓
Src Reconciliation Discrepancies module boundary
   ↓
reconciled recognition and source measurements
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation / discrepancies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnreconciledSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `JournalIntentRef`, `PostingReceipt`, `OperationId`, `OpenItemId`, `Currency`, `Scope`, `SourceRevision`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two equal USD 100 receivables link to the wrong debtors; reconciliation blocks despite equal control totals. Missing ledger reply must resolve by original operation. In a synthetic composition fixture, import each previously qualified child (`allocation_difference.rs`, `currency_difference.rs`, `discrepancy_evidence.rs`, `duplicate_posting.rs`, `ledger_services_binding.rs`, `missing_open_item.rs`, `missing_posting.rs`, `rounding_difference.rs`, `timing_difference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
