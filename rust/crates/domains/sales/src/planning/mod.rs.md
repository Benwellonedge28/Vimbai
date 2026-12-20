<!-- Src Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `budget_reference.rs`, `capacity_reference.rs`, `channel_target.rs`, `demand_inputs.rs`, `forecast_reference.rs`, `performance_comparison.rs`, `plan_line.rs`, `plan_revision.rs`, `product_target.rs`, `sales_plan.rs`, `sales_target.rs`, `salesperson_target.rs`, `seasonal_inputs.rs`, `territory_target.rs`. The pinned owner design declares `src/planning/mod.rs` at line 846.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `budget_reference.rs`, `capacity_reference.rs`, `channel_target.rs`, `demand_inputs.rs`, `forecast_reference.rs`, `performance_comparison.rs`, `plan_line.rs`, `plan_revision.rs`, `product_target.rs`, `sales_plan.rs`, `sales_target.rs`, `salesperson_target.rs`, `seasonal_inputs.rs`, `territory_target.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `budget_reference.rs`, `capacity_reference.rs`, `channel_target.rs`, `demand_inputs.rs`, `forecast_reference.rs`, `performance_comparison.rs`, `plan_line.rs`, `plan_revision.rs`, `product_target.rs`, `sales_plan.rs`, `sales_target.rs`, `salesperson_target.rs`, `seasonal_inputs.rs`, `territory_target.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved analytical projections and authoritative actuals
   ↓
Src Planning module boundary
   ↓
Sales target and performance readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by period, dimension and approved plan revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for plan edition, basis, scope/currency and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Forecast is not actual performance. Pin a USD 100 goal with USD 60 independently verified actual and one period gap. Show qualified actual with incomplete coverage; never project remaining USD 40 as verified unearned/won. Currency and period mismatches are explicitly incomparable. In a synthetic composition fixture, import each previously qualified child (`budget_reference.rs`, `capacity_reference.rs`, `channel_target.rs`, `demand_inputs.rs`, `forecast_reference.rs`, `performance_comparison.rs`, `plan_line.rs`, `plan_revision.rs`, `product_target.rs`, `sales_plan.rs`, `sales_target.rs`, `salesperson_target.rs`, `seasonal_inputs.rs`, `territory_target.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
