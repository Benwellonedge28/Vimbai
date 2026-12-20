<!-- Src Activity Based Budget Calculation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activity_budget_total.rs`, `activity_cost_projection.rs`, `calculation_evidence.rs`, `resource_requirement.rs`. The pinned owner design declares `src/activity_based_budget/calculation/mod.rs` at line 951.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `activity_budget_total.rs`, `activity_cost_projection.rs`, `calculation_evidence.rs`, `resource_requirement.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `activity_budget_total.rs`, `activity_cost_projection.rs`, `calculation_evidence.rs`, `resource_requirement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Src Activity Based Budget Calculation interface composition
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible activity based budget / calculation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. For this module, compare closure over `activity_budget_total.rs`, `activity_cost_projection.rs`, `calculation_evidence.rs`, `resource_requirement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
