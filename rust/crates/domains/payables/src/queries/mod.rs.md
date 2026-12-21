<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `aggregate_query.rs`, `allocation_lookup.rs`, `committed_snapshot.rs`, `creditor_lookup.rs`, `disputed_obligations.rs`, `expense_claim_lookup.rs`, `expense_summary_query.rs`, `historical_position.rs`, `invoice_lookup.rs`, `obligation_lookup.rs`, `open_item_lookup.rs`, `outstanding_obligations.rs`, `overdue_obligations.rs`, `pagination_binding.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `upcoming_obligations.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2649.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Ageing pins due basis and as-of, with restricted/disputed rows and provisional facts distinct. Partial output does not establish complete totals. Signal is recommendation only and cannot decide payments or legal roles. Expose declared child interfaces: `aggregate_query.rs`, `allocation_lookup.rs`, `committed_snapshot.rs`, `creditor_lookup.rs`, `disputed_obligations.rs`, `expense_claim_lookup.rs`, `expense_summary_query.rs`, `historical_position.rs`, `invoice_lookup.rs`, `obligation_lookup.rs`, `open_item_lookup.rs`, `outstanding_obligations.rs`, `overdue_obligations.rs`, `pagination_binding.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `upcoming_obligations.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `aggregate_query.rs`, `allocation_lookup.rs`, `committed_snapshot.rs`, `creditor_lookup.rs`, `disputed_obligations.rs`, `expense_claim_lookup.rs`, `expense_summary_query.rs`, `historical_position.rs`, `invoice_lookup.rs`, `obligation_lookup.rs`, `open_item_lookup.rs`, `outstanding_obligations.rs`, `overdue_obligations.rs`, `pagination_binding.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `upcoming_obligations.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified open-items and owner receipts
   ↓
Src Queries module boundary
   ↓
scoped reporting and supervised review
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `CursorMismatch`, `StaleSnapshot`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Cutoff`, `Scope`, `MeasureBasis`, `Currency`, `Cursor`, `Coverage`, `MetricStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals. In a synthetic composition fixture, import each previously qualified child (`aggregate_query.rs`, `allocation_lookup.rs`, `committed_snapshot.rs`, `creditor_lookup.rs`, `disputed_obligations.rs`, `expense_claim_lookup.rs`, `expense_summary_query.rs`, `historical_position.rs`, `invoice_lookup.rs`, `obligation_lookup.rs`, `open_item_lookup.rs`, `outstanding_obligations.rs`, `overdue_obligations.rs`, `pagination_binding.rs`, `settlement_lookup.rs`, `streaming_query.rs`, `upcoming_obligations.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
