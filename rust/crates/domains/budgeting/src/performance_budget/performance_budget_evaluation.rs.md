<!-- Budgeting performance budget evaluation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the performance budget evaluation contract for Budgeting `performance_budget`. The planned target `src/performance_budget/performance_budget_evaluation.rs` appears in the pinned master at source line 1135.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Keep performance budget evaluation attached to the named performance budget record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Budgeting performance budget evaluation contract
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible performance budget evaluation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. Separate synthetic fixture: For performance budget evaluation, compare a qualified closed snapshot to the same amounts from a later edition containing pending evidence. The earlier edition cannot acquire later evidence or label it an actual.
