# Ownership

This file owns the proposed `performance::mod` contract within Projects: Expose separately sourced operational, financial and contractual measures.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 1756; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose separately sourced operational, financial and contractual measures. For this family, authoritative observed, accepted and forecast states remain separate. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Performance facade exposes recorded actual measurements independently of estimate and missing inputs. Exact direct child contracts: `contractual_performance_reference.rs`, `financial_performance_reference.rs`, `measurement_context.rs`, `performance_exception.rs`, `performance_measure.rs`, `performance_period.rs`, `performance_threshold.rs`, `physical_performance.rs`, `productivity_measure.rs`, `quality_performance.rs`, `reconciliation.rs`, `resource_performance.rs`, `schedule_performance.rs`, `trend_reference.rs`, `variance_reference.rs`.

# Integration

```text
verified work and measurement definition
   ↓
performance::mod
   ↓
authorized Projects read and reporting consumers
```

Proposed input: `PerformanceObservation`; result: `MeasuredResult`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including IncomparableBasis / IncompleteObservations. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: measurement_id, population_id, cut, unit, method_version. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Actual metric A1 is zero, A2 is missing, A3 estimated 5; report all three separately.

Acceptance [M01](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m01) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
