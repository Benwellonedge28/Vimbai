<!-- Src Resource Budget module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resource budget module interfaces, including `resource_allocation.rs`, `resource_budget.rs`, `resource_capacity.rs`, `resource_consumption.rs`, `resource_quantity.rs`, `resource_requirement.rs`, `resource_shortage.rs`, `resource_surplus.rs`. The pinned owner design declares `src/resource_budget/mod.rs` at line 752.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `categories/`, `conversion/`, `resource_allocation.rs`, `resource_budget.rs`, `resource_capacity.rs`, `resource_consumption.rs`, `resource_quantity.rs`, `resource_requirement.rs`, `resource_shortage.rs`, `resource_surplus.rs`. Importing them does not authorize a mutation. Expose each previously verified child interface only in its declared role: `resource_allocation.rs`, `resource_budget.rs`, `resource_capacity.rs`, `resource_consumption.rs`, `resource_quantity.rs`, `resource_requirement.rs`, `resource_shortage.rs`, `resource_surplus.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Src Resource Budget module boundary
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible resource budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. In a synthetic composition fixture, import each previously qualified child (`resource_allocation.rs`, `resource_budget.rs`, `resource_capacity.rs`, `resource_consumption.rs`, `resource_quantity.rs`, `resource_requirement.rs`, `resource_shortage.rs`, `resource_surplus.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
