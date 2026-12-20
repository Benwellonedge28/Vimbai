<!-- Recovery context evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery context fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/recovery/recovery_context.rs` at line 2355.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Freeze source generation and pending original keys prior to selecting repair.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Recovery context evidence contract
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

**Proposed; NotRun.** Restore-state A references an older archive than proposal B. Keep both editions and avoid using B's label for already observed A records.
