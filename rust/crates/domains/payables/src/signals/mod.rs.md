<!-- Src Signals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `discount_expiry_signal.rs`, `duplicate_invoice_signal.rs`, `excessive_expense_signal.rs`, `funding_gap_signal.rs`, `intelligence_binding.rs`, `outstanding_advance_signal.rs`, `overdue_payment_signal.rs`, `recurring_bill_change_signal.rs`, `supplier_concentration_signal.rs`, `unclaimed_credit_signal.rs`, `unmatched_invoice_signal.rs`, `unresolved_dispute_signal.rs`, `upcoming_payment_signal.rs`. The pinned owner design declares `src/signals/mod.rs` at line 2423.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Ageing pins due basis and as-of, with restricted/disputed rows and provisional facts distinct. Partial output does not establish complete totals. Signal is recommendation only and cannot decide payments or legal roles. Expose declared child interfaces: `discount_expiry_signal.rs`, `duplicate_invoice_signal.rs`, `excessive_expense_signal.rs`, `funding_gap_signal.rs`, `intelligence_binding.rs`, `outstanding_advance_signal.rs`, `overdue_payment_signal.rs`, `recurring_bill_change_signal.rs`, `supplier_concentration_signal.rs`, `unclaimed_credit_signal.rs`, `unmatched_invoice_signal.rs`, `unresolved_dispute_signal.rs`, `upcoming_payment_signal.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `discount_expiry_signal.rs`, `duplicate_invoice_signal.rs`, `excessive_expense_signal.rs`, `funding_gap_signal.rs`, `intelligence_binding.rs`, `outstanding_advance_signal.rs`, `overdue_payment_signal.rs`, `recurring_bill_change_signal.rs`, `supplier_concentration_signal.rs`, `unclaimed_credit_signal.rs`, `unmatched_invoice_signal.rs`, `unresolved_dispute_signal.rs`, `upcoming_payment_signal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified open-items and owner receipts
   ↓
Src Signals interface composition
   ↓
scoped reporting and supervised review
~~~

# Scalability

No semantic limit is imposed on eligible signals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `CursorMismatch`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Cutoff`, `Scope`, `MeasureBasis`, `Currency`, `Cursor`, `Coverage`, `MetricStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. For this module, compare closure over `discount_expiry_signal.rs`, `duplicate_invoice_signal.rs`, `excessive_expense_signal.rs`, `funding_gap_signal.rs`, `intelligence_binding.rs`, `outstanding_advance_signal.rs`, `overdue_payment_signal.rs`, `recurring_bill_change_signal.rs`, `supplier_concentration_signal.rs`, `unclaimed_credit_signal.rs`, `unmatched_invoice_signal.rs`, `unresolved_dispute_signal.rs`, `upcoming_payment_signal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
