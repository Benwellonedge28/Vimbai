<!-- Src Performance Budget interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_proposal.rs`, `outcome_reference.rs`, `output_reference.rs`, `participation_evidence.rs`, `participation_scope.rs`, `participatory_allocation.rs`, `participatory_budget.rs`, `performance_budget.rs`, `performance_budget_evaluation.rs`, `performance_indicator_reference.rs`, `performance_objective.rs`, `performance_target.rs`, `proposal_evaluation.rs`, `resource_outcome_mapping.rs`, `selected_proposal.rs`, `stakeholder_reference.rs`, `unit_cost_target.rs`, `voting_result_reference.rs`. The pinned owner design declares `src/performance_budget/mod.rs` at line 1138.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `allocation_proposal.rs`, `outcome_reference.rs`, `output_reference.rs`, `participation_evidence.rs`, `participation_scope.rs`, `participatory_allocation.rs`, `participatory_budget.rs`, `performance_budget.rs`, `performance_budget_evaluation.rs`, `performance_indicator_reference.rs`, `performance_objective.rs`, `performance_target.rs`, `proposal_evaluation.rs`, `resource_outcome_mapping.rs`, `selected_proposal.rs`, `stakeholder_reference.rs`, `unit_cost_target.rs`, `voting_result_reference.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `allocation_proposal.rs`, `outcome_reference.rs`, `output_reference.rs`, `participation_evidence.rs`, `participation_scope.rs`, `participatory_allocation.rs`, `participatory_budget.rs`, `performance_budget.rs`, `performance_budget_evaluation.rs`, `performance_indicator_reference.rs`, `performance_objective.rs`, `performance_target.rs`, `proposal_evaluation.rs`, `resource_outcome_mapping.rs`, `selected_proposal.rs`, `stakeholder_reference.rs`, `unit_cost_target.rs`, `voting_result_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Src Performance Budget interface composition
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible performance budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. For this module, compare closure over `allocation_proposal.rs`, `outcome_reference.rs`, `output_reference.rs`, `participation_evidence.rs`, `participation_scope.rs`, `participatory_allocation.rs`, `participatory_budget.rs`, `performance_budget.rs`, `performance_budget_evaluation.rs`, `performance_indicator_reference.rs`, `performance_objective.rs`, `performance_target.rs`, `proposal_evaluation.rs`, `resource_outcome_mapping.rs`, `selected_proposal.rs`, `stakeholder_reference.rs`, `unit_cost_target.rs`, `voting_result_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
