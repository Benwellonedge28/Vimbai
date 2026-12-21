<!-- Src Optimisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `budget_constraint.rs`, `budget_optimisation.rs`, `decision_variable.rs`, `feasible_allocation.rs`, `funding_constraint.rs`, `infeasible_allocation.rs`, `legal_constraint_reference.rs`, `minimum_service_constraint.rs`, `optimisation_evidence.rs`, `optimisation_objective.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `resource_constraint.rs`, `tradeoff_analysis.rs`. The pinned owner design declares `src/optimisation/mod.rs` at line 2077.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Delegate reusable math to Calculations/Statistics/Actuarial. Do not run arbitrary executable expressions. Preserve scenario edition, uncertainty and freeze as-of cutoff; no future data in backtests or fabricated confidence. Plans and forecasts never become actuals. Expose declared child interfaces: `budget_constraint.rs`, `budget_optimisation.rs`, `decision_variable.rs`, `feasible_allocation.rs`, `funding_constraint.rs`, `infeasible_allocation.rs`, `legal_constraint_reference.rs`, `minimum_service_constraint.rs`, `optimisation_evidence.rs`, `optimisation_objective.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `resource_constraint.rs`, `tradeoff_analysis.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `budget_constraint.rs`, `budget_optimisation.rs`, `decision_variable.rs`, `feasible_allocation.rs`, `funding_constraint.rs`, `infeasible_allocation.rs`, `legal_constraint_reference.rs`, `minimum_service_constraint.rs`, `optimisation_evidence.rs`, `optimisation_objective.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `resource_constraint.rs`, `tradeoff_analysis.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scenario inputs and pure calculation owners
   ↓
Src Optimisation interface composition
   ↓
budget projections and decision review
~~~

# Scalability

No semantic limit is imposed on eligible optimisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `Infeasible`, `CycleDetected`, `IntervalUnavailable`, `UnqualifiedActual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `InputSnapshot`, `AssumptionEdition`, `ModelEdition`, `Cutoff`, `Interval`, `ResultKind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A fixed-budget forecast is USD 100 with no confidence evidence. Report point estimate and IntervalUnavailable, not ±10%. Reject a cyclic scenario plan before evaluating any node. For this module, compare closure over `budget_constraint.rs`, `budget_optimisation.rs`, `decision_variable.rs`, `feasible_allocation.rs`, `funding_constraint.rs`, `infeasible_allocation.rs`, `legal_constraint_reference.rs`, `minimum_service_constraint.rs`, `optimisation_evidence.rs`, `optimisation_objective.rs`, `optimisation_result.rs`, `optimisation_solver_reference.rs`, `resource_constraint.rs`, `tradeoff_analysis.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
