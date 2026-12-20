<!-- Src Continuous interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `committed_snapshot_binding.rs`, `continuous_reconciliation.rs`, `current_unallocated_receipts.rs`, `effective_date_projection.rs`, `incremental_projection.rs`, `projection_freshness.rs`. The pinned owner design declares `src/continuous/mod.rs` at line 2078.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Expose declared child interfaces: `committed_snapshot_binding.rs`, `continuous_context.rs`, `continuous_reconciliation.rs`, `current_credit_exposure.rs`, `current_loss_allowance_binding.rs`, `current_net_carrying_amount.rs`, `current_overdue_amount.rs`, `current_receivables.rs`, `current_unallocated_receipts.rs`, `effective_date_projection.rs`, `incremental_projection.rs`, `projection_freshness.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `committed_snapshot_binding.rs`, `continuous_reconciliation.rs`, `current_unallocated_receipts.rs`, `effective_date_projection.rs`, `incremental_projection.rs`, `projection_freshness.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Src Continuous interface composition
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible continuous module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. For this module, compare closure over `committed_snapshot_binding.rs`, `continuous_reconciliation.rs`, `current_unallocated_receipts.rs`, `effective_date_projection.rs`, `incremental_projection.rs`, `projection_freshness.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
