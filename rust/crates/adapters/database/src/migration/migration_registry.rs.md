<!-- Migration registry evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the migration registry fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/migration/migration_registry.rs` at line 1864.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Prevent duplicate active migrations for the same store scope and phase.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Migration registry evidence contract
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

**Proposed; NotRun.** Two mock migration candidates name revision 3 for one store and another lists revision 3 for a different store. Count independent store scopes and report duplicate phase only inside a scope.
