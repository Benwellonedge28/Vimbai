<!-- Src Forecasting module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named forecasting module interfaces, including `alternative_scenario.rs`, `baseline_scenario.rs`, `capacity_scenario.rs`, `completion_cost_forecast.rs`, `cost_forecast.rs`, `cost_scenario.rs`, `currency_scenario.rs`, `demand_scenario.rs`, `forecast_actual_comparison.rs`, `forecast_assumption.rs`, `forecast_profile.rs`, `forecast_revision.rs`, `forecast_uncertainty.rs`, `inflation_scenario.rs`, `operating_cost_forecast.rs`, `production_cost_forecast.rs`, `resource_price_forecast.rs`, `scenario_comparison.rs`, `sensitivity_request.rs`, `supply_disruption_scenario.rs`. The pinned owner design declares `src/forecasting/mod.rs` at line 2180.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep measured constraints and hypothetical changes separate. Opportunity costs and capital charges are advisory unless existing policy owners recognize an independent business event. Declare only these mapped child interfaces: `alternative_scenario.rs`, `baseline_scenario.rs`, `capacity_scenario.rs`, `completion_cost_forecast.rs`, `cost_forecast.rs`, `cost_scenario.rs`, `currency_scenario.rs`, `demand_scenario.rs`, `forecast_actual_comparison.rs`, `forecast_assumption.rs`, `forecast_profile.rs`, `forecast_revision.rs`, `forecast_uncertainty.rs`, `inflation_scenario.rs`, `operating_cost_forecast.rs`, `production_cost_forecast.rs`, `resource_price_forecast.rs`, `scenario_comparison.rs`, `sensitivity_request.rs`, `supply_disruption_scenario.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `alternative_scenario.rs`, `baseline_scenario.rs`, `capacity_scenario.rs`, `completion_cost_forecast.rs`, `cost_forecast.rs`, `cost_scenario.rs`, `currency_scenario.rs`, `demand_scenario.rs`, `forecast_actual_comparison.rs`, `forecast_assumption.rs`, `forecast_profile.rs`, `forecast_revision.rs`, `forecast_uncertainty.rs`, `inflation_scenario.rs`, `operating_cost_forecast.rs`, `production_cost_forecast.rs`, `resource_price_forecast.rs`, `scenario_comparison.rs`, `sensitivity_request.rs`, `supply_disruption_scenario.rs`. Importing the group dispatches no work.

# Integration

~~~text
scenario assumptions and capacity evidence
   ↓
Src Forecasting module boundary
   ↓
management decision review
~~~

# Scalability

No semantic limit is imposed on legitimate forecasting module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ScenarioMissing`, `Infeasible`, `UnsupportedConstraint`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `ScenarioId`, `AssumptionsRevision`, `ConstraintId`, `CapacityUnit`, `FeasibleStatus`, `EvidenceRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A forecast requests 12 units at 1 machine-hour each when qualified capacity is 10 hours. Return the binding 10-hour constraint and unresolved 2-unit gap rather than silently truncating. In a synthetic composition fixture, import each previously qualified child (`alternative_scenario.rs`, `baseline_scenario.rs`, `capacity_scenario.rs`, `completion_cost_forecast.rs`, `cost_forecast.rs`, `cost_scenario.rs`, `currency_scenario.rs`, `demand_scenario.rs`, `forecast_actual_comparison.rs`, `forecast_assumption.rs`, `forecast_profile.rs`, `forecast_revision.rs`, `forecast_uncertainty.rs`, `inflation_scenario.rs`, `operating_cost_forecast.rs`, `production_cost_forecast.rs`, `resource_price_forecast.rs`, `scenario_comparison.rs`, `sensitivity_request.rs`, `supply_disruption_scenario.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
