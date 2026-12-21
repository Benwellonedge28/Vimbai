<!-- Budgeting programme budget performance contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the programme budget performance contract for Budgeting `programme_budget`. The planned target `src/programme_budget/programme_budget_performance.rs` appears in the pinned master at source line 1090.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas; no external dispatch, physical control, or financial effect.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Keep programme budget performance attached to the named programme budget record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Budgeting programme budget performance contract
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible programme budget performance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for programme budget performance from another Book or owner revision. The current programme budget performance evidence must not qualify, even with equal values; neither record is rewritten.
