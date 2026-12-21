<!-- Causal relationship evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the causal relationship fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/causality/causal_relationship.rs` at line 1155.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

A known chain A before B remains ordered while an independent event C has no assumed precedence merely because its timestamp is smaller.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Causal relationship evidence contract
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

**Proposed; NotRun.** A known chain A before B remains ordered while an independent event C has no assumed precedence merely because its timestamp is smaller.
