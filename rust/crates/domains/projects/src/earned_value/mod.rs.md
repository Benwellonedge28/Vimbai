# Ownership

This file owns the proposed `earned_value::mod` contract within Projects: Export performance-measure inputs and results without owning monetary calculation primitives.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 1784; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Export performance-measure inputs and results without owning monetary calculation primitives. For this family, each input must belong to the same scope and approved edition; Common and Calculations own exact values and arithmetic. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Forecast and independently supplied actual value reports retain exact source basis and edition. Exact direct child contracts: `actual_cost_reference.rs`, `budget_at_completion_reference.rs`, `calculation_reference.rs`, `cost_performance_index.rs`, `cost_variance.rs`, `earned_value.rs`, `estimate_at_completion.rs`, `estimate_to_complete.rs`, `measurement_baseline.rs`, `measurement_method.rs`, `measurement_snapshot.rs`, `measurement_validation.rs`, `planned_value.rs`, `reconciliation.rs`, `schedule_performance_index.rs`, `schedule_variance.rs`, `to_complete_performance_index.rs`, `variance_at_completion.rs`.

# Integration

```text
approved baseline, accepted work and reported actual costs
   ↓
earned_value::mod
   ↓
Projects performance reporting
```

Proposed input: `EarnedValueInputs`; result: `QualifiedMetricOrUnavailable`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Record exact inputs, approved arithmetic/rounding policy, cutoff and method edition. Changing assumptions yields a new result, never a rewrite of old facts.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including MissingCost / IncompatibleBasis / UndefinedRatio. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: baseline_id, baseline_revision, method, cutoff, currency, optional_operands. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Synthetic forecast 10 and actual 7 reported on different editions; do not aggregate both as actual result.

Acceptance [M02](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m02) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
