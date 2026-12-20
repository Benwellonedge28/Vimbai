<!-- Operation selection evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the operation selection fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/pull/selection/operation_selection.rs` at line 1049.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Select stable ordered positions within pinned cut; stale source range produces an explicit gap.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Operation selection evidence contract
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

**Proposed; NotRun.** Group local operations by declared previous cut and preserve missing predecessor independently; selecting entries does not prove application.
