<!-- Serialization conflict evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the serialization conflict fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/concurrency/conflicts/serialization_conflict.rs` at line 1414.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Two mock transactions read the same snapshot; after one snapshot advances, an explicitly incompatible observation remains conflict and does not qualify a mixed snapshot.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Serialization conflict evidence contract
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

**Proposed; NotRun.** Two mock transactions read the same snapshot; after one snapshot advances, an explicitly incompatible observation remains conflict and does not qualify a mixed snapshot.
