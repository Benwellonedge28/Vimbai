<!-- Identity collision evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the identity collision fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/conflict_detection/detection/identity_collision.rs` at line 1262.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Identical display labels with different original IDs do not imply duplicate; conflicting contents for one original ID are separately visible.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Identity collision evidence contract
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

**Proposed; NotRun.** Identical display labels with different original IDs do not imply duplicate; conflicting contents for one original ID are separately visible.
