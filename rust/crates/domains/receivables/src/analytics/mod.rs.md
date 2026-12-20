<!-- Src Analytics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `analytics_evidence.rs`, `bad_debt_ratio_binding.rs`, `historical_comparison.rs`, `overdue_ratio_binding.rs`. The pinned owner design declares `src/analytics/mod.rs` at line 2240.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Expose declared child interfaces: `analytics_evidence.rs`, `average_collection_period_binding.rs`, `bad_debt_ratio_binding.rs`, `collection_effectiveness_binding.rs`, `credit_utilisation_binding.rs`, `days_sales_outstanding_binding.rs`, `debtor_concentration_binding.rs`, `historical_comparison.rs`, `overdue_ratio_binding.rs`, `payment_behaviour_analysis.rs`, `portfolio_segmentation.rs`, `receivable_turnover_binding.rs`, `recovery_rate_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `analytics_evidence.rs`, `bad_debt_ratio_binding.rs`, `historical_comparison.rs`, `overdue_ratio_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Src Analytics interface composition
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible analytics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. For this module, compare closure over `analytics_evidence.rs`, `bad_debt_ratio_binding.rs`, `historical_comparison.rs`, `overdue_ratio_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
