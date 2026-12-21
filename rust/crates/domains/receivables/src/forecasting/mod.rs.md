<!-- Src Forecasting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named forecasting module interfaces, including `budget_forecast_binding.rs`, `contractual_collection_schedule.rs`, `expected_collection_schedule.rs`, `forecast_provenance.rs`, `overdue_collection_projection.rs`. The pinned owner design declares `src/forecasting/mod.rs` at line 2107.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Report exact stable scope and evidence; analytical projections and risk signals do not alter amounts due or establish settlement. Incomplete dataset, verified zero and no matching items are distinct. Expose declared child interfaces: `budget_forecast_binding.rs`, `collection_probability_binding.rs`, `contractual_collection_schedule.rs`, `expected_cash_flow_binding.rs`, `expected_collection_schedule.rs`, `forecast_context.rs`, `forecast_provenance.rs`, `overdue_collection_projection.rs`, `payment_behaviour_binding.rs`, `scenario_binding.rs`, `treasury_forecast_binding.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `budget_forecast_binding.rs`, `contractual_collection_schedule.rs`, `expected_collection_schedule.rs`, `forecast_provenance.rs`, `overdue_collection_projection.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified balances and snapshot policies
   ↓
Src Forecasting module boundary
   ↓
scoped accounting/operational views
~~~

# Scalability

No semantic limit is imposed on eligible forecasting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IncompleteSnapshot`, `CursorMismatch`, `MetricUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Period`, `Currency`, `MetricEdition`, `Coverage`, `Cursor`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot. In a synthetic composition fixture, import each previously qualified child (`budget_forecast_binding.rs`, `contractual_collection_schedule.rs`, `expected_collection_schedule.rs`, `forecast_provenance.rs`, `overdue_collection_projection.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
