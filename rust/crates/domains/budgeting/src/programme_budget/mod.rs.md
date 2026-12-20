<!-- Src Programme Budget interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cofunding_requirement.rs`, `cost_to_complete_projection.rs`, `donor_reference.rs`, `eligible_expenditure_profile.rs`, `estimate_at_completion.rs`, `funding_agreement_reference.rs`, `milestone_budget.rs`, `programme_allocation.rs`, `programme_budget.rs`, `programme_budget_performance.rs`, `programme_expenditure_plan.rs`, `programme_objective.rs`, `programme_reference.rs`, `programme_resource_plan.rs`, `project_budget.rs`, `project_budget_performance.rs`, `project_contingency.rs`, `project_cost_baseline.rs`, `project_reference.rs`, `restricted_allocation.rs`, `work_package_reference.rs`. The pinned owner design declares `src/programme_budget/mod.rs` at line 1105.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `cofunding_requirement.rs`, `cost_to_complete_projection.rs`, `donor_reference.rs`, `eligible_expenditure_profile.rs`, `estimate_at_completion.rs`, `funding_agreement_reference.rs`, `grant_budget.rs`, `grant_budget_amendment.rs`, `grant_budget_performance.rs`, `grant_reference.rs`, `milestone_budget.rs`, `programme_allocation.rs`, `programme_budget.rs`, `programme_budget_performance.rs`, `programme_expenditure_plan.rs`, `programme_objective.rs`, `programme_reference.rs`, `programme_resource_plan.rs`, `project_budget.rs`, `project_budget_performance.rs`, `project_contingency.rs`, `project_cost_baseline.rs`, `project_reference.rs`, `restricted_allocation.rs`, `unspent_grant_allocation.rs`, `work_package_reference.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `cofunding_requirement.rs`, `cost_to_complete_projection.rs`, `donor_reference.rs`, `eligible_expenditure_profile.rs`, `estimate_at_completion.rs`, `funding_agreement_reference.rs`, `milestone_budget.rs`, `programme_allocation.rs`, `programme_budget.rs`, `programme_budget_performance.rs`, `programme_expenditure_plan.rs`, `programme_objective.rs`, `programme_reference.rs`, `programme_resource_plan.rs`, `project_budget.rs`, `project_budget_performance.rs`, `project_contingency.rs`, `project_cost_baseline.rs`, `project_reference.rs`, `restricted_allocation.rs`, `work_package_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Src Programme Budget interface composition
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible programme budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. For this module, compare closure over `cofunding_requirement.rs`, `cost_to_complete_projection.rs`, `donor_reference.rs`, `eligible_expenditure_profile.rs`, `estimate_at_completion.rs`, `funding_agreement_reference.rs`, `milestone_budget.rs`, `programme_allocation.rs`, `programme_budget.rs`, `programme_budget_performance.rs`, `programme_expenditure_plan.rs`, `programme_objective.rs`, `programme_reference.rs`, `programme_resource_plan.rs`, `project_budget.rs`, `project_budget_performance.rs`, `project_contingency.rs`, `project_cost_baseline.rs`, `project_reference.rs`, `restricted_allocation.rs`, `work_package_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
