# Ownership

This file owns the proposed `forecasting::mod` contract within Projects: Expose forecast revisions separately from accepted baselines and verified actuals.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 1891; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose forecast revisions separately from accepted baselines and verified actuals. For this family, forecast never substitutes for a historical actual or approved baseline. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: A forecast output preserves estimate kind and input cut; a later actual observation is a distinct record. Exact direct child contracts: `cash_flow_forecast_reference.rs`, `completion_date_forecast.rs`, `confidence_interval_reference.rs`, `cost_forecast_reference.rs`, `forecast.rs`, `forecast_assumption.rs`, `forecast_comparison.rs`, `forecast_method.rs`, `forecast_revision.rs`, `forecast_validation.rs`, `funding_forecast_reference.rs`, `material_demand_forecast.rs`, `remaining_duration_forecast.rs`, `resource_demand_forecast.rs`, `revenue_forecast_reference.rs`, `uncertainty_reference.rs`.

# Integration

```text
verified cut, remaining work and explicit assumptions
   ↓
forecasting::mod
   ↓
Projects planning and reporting
```

Proposed input: `ForecastInput`; result: `ForecastEdition`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Record exact inputs, approved arithmetic/rounding policy, cutoff and method edition. Changing assumptions yields a new result, never a rewrite of old facts.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including InsufficientInputs / MixedBasis. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: assumption_set, method_version, horizon, requested_cut. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Forecast F1 estimates 20 and observation O1 reports 18; report both kinds separately without overwriting F1.

Acceptance [M03](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m03) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
