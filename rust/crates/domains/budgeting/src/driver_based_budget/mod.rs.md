<!-- Src Driver Based Budget interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activity_adjusted_budget.rs`, `activity_level.rs`, `baseline_adjustment.rs`, `driver_based_budget.rs`, `driver_dependency_graph.rs`, `driver_formula.rs`, `driver_projection.rs`, `driver_relationship.rs`, `driver_validation.rs`, `exceptional_adjustment.rs`, `financial_driver.rs`, `fixed_cost_component.rs`, `flexible_budget.rs`, `flexible_budget_calculation.rs`, `flexible_budget_variance.rs`, `growth_adjustment.rs`, `incremental_budget.rs`, `incremental_budget_evidence.rs`, `inflation_adjustment.rs`, `mixed_cost_component.rs`, `operational_driver.rs`, `prior_budget_reference.rs`, `step_cost_component.rs`, `structural_adjustment.rs`, `variable_cost_component.rs`. The pinned owner design declares `src/driver_based_budget/mod.rs` at line 1035.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `activity_adjusted_budget.rs`, `activity_level.rs`, `baseline_adjustment.rs`, `driver_based_budget.rs`, `driver_dependency_graph.rs`, `driver_formula.rs`, `driver_projection.rs`, `driver_relationship.rs`, `driver_validation.rs`, `exceptional_adjustment.rs`, `financial_driver.rs`, `fixed_cost_component.rs`, `flexible_budget.rs`, `flexible_budget_calculation.rs`, `flexible_budget_variance.rs`, `growth_adjustment.rs`, `incremental_budget.rs`, `incremental_budget_evidence.rs`, `inflation_adjustment.rs`, `mixed_cost_component.rs`, `operational_driver.rs`, `prior_budget_reference.rs`, `step_cost_component.rs`, `structural_adjustment.rs`, `variable_cost_component.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `activity_adjusted_budget.rs`, `activity_level.rs`, `baseline_adjustment.rs`, `driver_based_budget.rs`, `driver_dependency_graph.rs`, `driver_formula.rs`, `driver_projection.rs`, `driver_relationship.rs`, `driver_validation.rs`, `exceptional_adjustment.rs`, `financial_driver.rs`, `fixed_cost_component.rs`, `flexible_budget.rs`, `flexible_budget_calculation.rs`, `flexible_budget_variance.rs`, `growth_adjustment.rs`, `incremental_budget.rs`, `incremental_budget_evidence.rs`, `inflation_adjustment.rs`, `mixed_cost_component.rs`, `operational_driver.rs`, `prior_budget_reference.rs`, `step_cost_component.rs`, `structural_adjustment.rs`, `variable_cost_component.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Src Driver Based Budget interface composition
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible driver based budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. For this module, compare closure over `activity_adjusted_budget.rs`, `activity_level.rs`, `baseline_adjustment.rs`, `driver_based_budget.rs`, `driver_dependency_graph.rs`, `driver_formula.rs`, `driver_projection.rs`, `driver_relationship.rs`, `driver_validation.rs`, `exceptional_adjustment.rs`, `financial_driver.rs`, `fixed_cost_component.rs`, `flexible_budget.rs`, `flexible_budget_calculation.rs`, `flexible_budget_variance.rs`, `growth_adjustment.rs`, `incremental_budget.rs`, `incremental_budget_evidence.rs`, `inflation_adjustment.rs`, `mixed_cost_component.rs`, `operational_driver.rs`, `prior_budget_reference.rs`, `step_cost_component.rs`, `structural_adjustment.rs`, `variable_cost_component.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
