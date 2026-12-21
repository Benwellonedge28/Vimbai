<!-- Version vector evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the version vector fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/causality/clocks/version_vector.rs` at line 1163.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

A fixture with incomparable replica observations remains concurrent; neither observation is implied to contain the other.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Version vector evidence contract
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

**Proposed; NotRun.** A fixture with incomparable replica observations remains concurrent; neither observation is implied to contain the other.
