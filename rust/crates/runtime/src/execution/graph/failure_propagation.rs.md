<!-- Failure propagation evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the failure propagation fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/execution/graph/failure_propagation.rs` at line 452.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Block only dependent nodes when a prerequisite fails; keep independent node results and preserve unresolved predecessors.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Failure propagation evidence contract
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

**Proposed; NotRun.** A fixture predecessor has explicit failure, a second predecessor is unobserved, and unrelated step C succeeds. Preserve the three independently scoped outcomes.
