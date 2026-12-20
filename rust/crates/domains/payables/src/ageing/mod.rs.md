<!-- Src Ageing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ageing_basis.rs`, `ageing_bucket.rs`, `ageing_context.rs`, `ageing_policy.rs`, `ageing_reconciliation.rs`, `ageing_snapshot.rs`, `bucket_configuration.rs`, `consolidated_ageing.rs`, `creditor_ageing.rs`, `disputed_obligations.rs`, `due_date_ageing.rs`, `historical_ageing.rs`, `invoice_date_ageing.rs`, `overdue_classification.rs`, `undated_obligations.rs`. The pinned owner design declares `src/ageing/mod.rs` at line 1444.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Ageing pins due basis and as-of, with restricted/disputed rows and provisional facts distinct. Partial output does not establish complete totals. Signal is recommendation only and cannot decide payments or legal roles. Expose declared child interfaces: `ageing_basis.rs`, `ageing_bucket.rs`, `ageing_context.rs`, `ageing_policy.rs`, `ageing_reconciliation.rs`, `ageing_snapshot.rs`, `bucket_configuration.rs`, `consolidated_ageing.rs`, `creditor_ageing.rs`, `disputed_obligations.rs`, `due_date_ageing.rs`, `historical_ageing.rs`, `invoice_date_ageing.rs`, `overdue_classification.rs`, `undated_obligations.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `ageing_basis.rs`, `ageing_bucket.rs`, `ageing_context.rs`, `ageing_policy.rs`, `ageing_reconciliation.rs`, `ageing_snapshot.rs`, `bucket_configuration.rs`, `consolidated_ageing.rs`, `creditor_ageing.rs`, `disputed_obligations.rs`, `due_date_ageing.rs`, `historical_ageing.rs`, `invoice_date_ageing.rs`, `overdue_classification.rs`, `undated_obligations.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified open-items and owner receipts
   ↓
Src Ageing interface composition
   ↓
scoped reporting and supervised review
~~~

# Scalability

No semantic limit is imposed on eligible ageing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `CursorMismatch`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Cutoff`, `Scope`, `MeasureBasis`, `Currency`, `Cursor`, `Coverage`, `MetricStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. For this module, compare closure over `ageing_basis.rs`, `ageing_bucket.rs`, `ageing_context.rs`, `ageing_policy.rs`, `ageing_reconciliation.rs`, `ageing_snapshot.rs`, `bucket_configuration.rs`, `consolidated_ageing.rs`, `creditor_ageing.rs`, `disputed_obligations.rs`, `due_date_ageing.rs`, `historical_ageing.rs`, `invoice_date_ageing.rs`, `overdue_classification.rs`, `undated_obligations.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
