<!-- Causal dependency evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the causal dependency fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/causality/causal_dependency.rs` at line 1156.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

A synthetic operation names a predecessor that is not in covered history

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Causal dependency evidence contract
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

**Proposed; NotRun.** A synthetic operation names a predecessor that is not in covered history. Preserve missing dependency and no claim that the successor applied.
