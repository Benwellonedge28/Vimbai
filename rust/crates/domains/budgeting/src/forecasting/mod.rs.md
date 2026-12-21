<!-- Src Forecasting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named forecasting module interfaces, including `forecast.rs`, `forecast_assumptions.rs`, `forecast_context.rs`, `forecast_definition.rs`, `forecast_horizon.rs`, `forecast_input_snapshot.rs`, `forecast_model_reference.rs`, `forecast_request.rs`, `forecast_result.rs`, `forecast_target.rs`, `forecast_version.rs`. The pinned owner design declares `src/forecasting/mod.rs` at line 1773.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared child interfaces: `evaluation/`, `forecast.rs`, `forecast_assumptions.rs`, `forecast_context.rs`, `forecast_definition.rs`, `forecast_horizon.rs`, `forecast_input_snapshot.rs`, `forecast_model_reference.rs`, `forecast_request.rs`, `forecast_result.rs`, `forecast_target.rs`, `forecast_version.rs`, `lifecycle/`, `methods/`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `forecast.rs`, `forecast_assumptions.rs`, `forecast_context.rs`, `forecast_definition.rs`, `forecast_horizon.rs`, `forecast_input_snapshot.rs`, `forecast_model_reference.rs`, `forecast_request.rs`, `forecast_result.rs`, `forecast_target.rs`, `forecast_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved scenario inputs and pure calculation owners
   ↓
Src Forecasting module boundary
   ↓
budget projections and decision review
~~~

# Scalability

No semantic limit is imposed on eligible forecasting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A fixed-budget forecast is USD 100 with no confidence evidence. Report point estimate and IntervalUnavailable, not ±10%. Reject a cyclic scenario plan before evaluating any node. In a synthetic composition fixture, import each previously qualified child (`forecast.rs`, `forecast_assumptions.rs`, `forecast_context.rs`, `forecast_definition.rs`, `forecast_horizon.rs`, `forecast_input_snapshot.rs`, `forecast_model_reference.rs`, `forecast_request.rs`, `forecast_result.rs`, `forecast_target.rs`, `forecast_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
