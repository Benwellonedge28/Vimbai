<!-- Storage failure detection evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the storage failure detection fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/durability/storage_failure_detection.rs` at line 2228.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

A local read failure and a missing completion acknowledgement produce separately recorded states; unrelated successful partition evidence remains intact.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Storage failure detection evidence contract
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

**Proposed; NotRun.** A local read failure and a missing completion acknowledgement produce separately recorded states; unrelated successful partition evidence remains intact.
