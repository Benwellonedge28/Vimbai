<!-- Uniqueness conflict evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the uniqueness conflict fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/concurrency/conflicts/uniqueness_conflict.rs` at line 1413.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Two attempted fixture inserts use equal stable record identity with unlike value; preserve the existing verified row separately from the rejected conflicting observation.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Uniqueness conflict evidence contract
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

**Proposed; NotRun.** Two attempted fixture inserts use equal stable record identity with unlike value; preserve the existing verified row separately from the rejected conflicting observation.
