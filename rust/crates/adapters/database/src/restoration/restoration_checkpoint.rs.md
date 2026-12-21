<!-- Restoration checkpoint evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the restoration checkpoint fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/restoration/restoration_checkpoint.rs` at line 2314.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Persist completed stages against original snapshot lineage; never resume partial install under another plan.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Restoration checkpoint evidence contract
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

**Proposed; NotRun.** A staged checkpoint survives local restoration, but its source edition differs. Require exact qualified version and report prior checkpoint explicitly as historical.
