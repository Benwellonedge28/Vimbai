<!-- Storage evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the storage fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/resources/budgets/storage.rs` at line 655.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Retain headroom for durable checkpoint and recovery; fail new spool writes without deleting unresolved markers.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Storage evidence contract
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

**Proposed; NotRun.** Test declared 100 units, observed 80 at an old cut and unknown current availability. Present both facts, but do not infer 20 of current availability.
