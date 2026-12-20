<!-- Src Zero Based Budget Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src zero based budget evaluation module surface and declared child composition, including `cost_benefit_reference.rs`, `evaluation_evidence.rs`, `impact_if_reduced.rs`, `impact_if_rejected.rs`, `package_evaluation.rs`. The pinned owner design declares `src/zero_based_budget/evaluation/mod.rs` at line 989.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `cost_benefit_reference.rs`, `evaluation_evidence.rs`, `impact_if_reduced.rs`, `impact_if_rejected.rs`, `package_evaluation.rs`. Importing them does not authorize a mutation. Keep the previously verified interfaces `cost_benefit_reference.rs`, `evaluation_evidence.rs`, `impact_if_reduced.rs`, `impact_if_rejected.rs`, `package_evaluation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
Src Zero Based Budget Evaluation composition boundary
   ↓
budgeted allocations and independent approval
~~~

# Scalability

No semantic limit is imposed on eligible zero based budget / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. Exercise the composition with the verified neighboring interfaces `cost_benefit_reference.rs`, `evaluation_evidence.rs`, `impact_if_reduced.rs`, `impact_if_rejected.rs`, `package_evaluation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
