<!-- Reconciliation evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/durable_execution/reconciliation.rs` at line 616.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Resolve pending markers against owner receipts with matching scope, operation and digest; conflicting evidence quarantines the workload.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Reconciliation evidence contract
   ↓
The scoped evidence consumer and proposed regression harness
~~~

# Scalability

Use provisioned processing budgets; show unfinished coverage rather than changing a prior qualified record.

# Determinism

Freeze the scoped observation and owner version before comparing; stable identifiers distinguish original and later evidence.

# Resource safety

Use bounded safe Rust fixtures with isolated in-process resources and no live provider calls.

# Errors

Distinguish unsupported input, incomplete coverage, conflicting result and unavailable source evidence.

# Serialization

Keep stable record identity, scope, observed edition and explicit outcome separate; unknown does not encode success.

# Testing

**Proposed; NotRun.** Look up an unknown mock result by original identity; if owner later returns exact observed outcome, reconcile one item without emitting a second business effect.
