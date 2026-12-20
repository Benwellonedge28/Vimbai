<!-- Src Stress Testing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assumption_distribution_reference.rs`, `budget_stress_test.rs`, `budget_uncertainty.rs`, `combined_shock.rs`, `confidence_interval_reference.rs`, `cost_shock.rs`, `exchange_rate_shock.rs`, `expected_budget_outcome.rs`, `funding_shortfall_test.rs`, `outcome_quantile_reference.rs`, `prediction_interval_reference.rs`, `revenue_shock.rs`, `reverse_stress_test.rs`, `scenario_probability.rs`, `simulation_request.rs`, `simulation_result.rs`, `stress_evidence.rs`, `stress_result.rs`, `stress_scenario.rs`, `stress_variable.rs`, `uncertainty_evidence.rs`. The pinned owner design declares `src/stress_testing/mod.rs` at line 2054.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared child interfaces: `assumption_distribution_reference.rs`, `budget_stress_test.rs`, `budget_uncertainty.rs`, `combined_shock.rs`, `confidence_interval_reference.rs`, `cost_shock.rs`, `exchange_rate_shock.rs`, `expected_budget_outcome.rs`, `funding_shortfall_test.rs`, `outcome_quantile_reference.rs`, `prediction_interval_reference.rs`, `revenue_shock.rs`, `reverse_stress_test.rs`, `scenario_probability.rs`, `simulation_request.rs`, `simulation_result.rs`, `stress_evidence.rs`, `stress_result.rs`, `stress_scenario.rs`, `stress_variable.rs`, `uncertainty_evidence.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `assumption_distribution_reference.rs`, `budget_stress_test.rs`, `budget_uncertainty.rs`, `combined_shock.rs`, `confidence_interval_reference.rs`, `cost_shock.rs`, `exchange_rate_shock.rs`, `expected_budget_outcome.rs`, `funding_shortfall_test.rs`, `outcome_quantile_reference.rs`, `prediction_interval_reference.rs`, `revenue_shock.rs`, `reverse_stress_test.rs`, `scenario_probability.rs`, `simulation_request.rs`, `simulation_result.rs`, `stress_evidence.rs`, `stress_result.rs`, `stress_scenario.rs`, `stress_variable.rs`, `uncertainty_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scenario inputs and pure calculation owners
   ↓
Src Stress Testing interface composition
   ↓
budget projections and decision review
~~~

# Scalability

No semantic limit is imposed on eligible stress testing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A fixed-budget forecast is USD 100 with no confidence evidence. Report point estimate and IntervalUnavailable, not ±10%. Reject a cyclic scenario plan before evaluating any node. For this module, compare closure over `assumption_distribution_reference.rs`, `budget_stress_test.rs`, `budget_uncertainty.rs`, `combined_shock.rs`, `confidence_interval_reference.rs`, `cost_shock.rs`, `exchange_rate_shock.rs`, `expected_budget_outcome.rs`, `funding_shortfall_test.rs`, `outcome_quantile_reference.rs`, `prediction_interval_reference.rs`, `revenue_shock.rs`, `reverse_stress_test.rs`, `scenario_probability.rs`, `simulation_request.rs`, `simulation_result.rs`, `stress_evidence.rs`, `stress_result.rs`, `stress_scenario.rs`, `stress_variable.rs`, `uncertainty_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
