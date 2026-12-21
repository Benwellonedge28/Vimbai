<!-- Migration conformance evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the migration conformance fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/migration/verification/migration_conformance.rs` at line 1905.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Inject interruption at each phase and establish activation only after verification.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Migration conformance evidence contract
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

**Proposed; NotRun.** Check prior and new synthetic schema observations with matching version declared but missing compatible readback. Report verification incomplete rather than relying on version labels.
