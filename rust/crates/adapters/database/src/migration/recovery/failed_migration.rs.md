<!-- Failed migration evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the failed migration fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/migration/recovery/failed_migration.rs` at line 1896.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Persist classified failure and safe recovery boundary; quarantine partial incompatible output.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Failed migration evidence contract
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

**Proposed; NotRun.** A local migration has explicit failure for step 2 and qualified step 1 observation. Do not erase step 1 or turn partial evidence into full success.
