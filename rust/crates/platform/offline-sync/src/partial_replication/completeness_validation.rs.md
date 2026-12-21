<!-- Completeness validation evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the completeness validation fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/partial_replication/completeness_validation.rs` at line 1562.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Gate qualified outputs on required coverage; valid subset is an explicitly partial result.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Completeness validation evidence contract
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

**Proposed; NotRun.** Equal counts at two cuts do not qualify full coverage when identities differ; show missing components exactly in the mock observation.
