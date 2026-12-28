<!-- Incremental execution evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the incremental execution fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/execution/graph/incremental_execution.rs` at line 453.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Reuse cached node results only when plan revision, input digest and output evidence match; invalidate transitive dependents otherwise.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Incremental execution evidence contract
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

**Proposed; NotRun.** Resume fixture plan at step 3 after two previously recorded steps. Verify preserved evidence for steps 1 and 2, and step 3 does not qualify until an owner observation exists.
