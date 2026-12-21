<!-- Hybrid clock evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the hybrid clock fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/causality/clocks/hybrid_clock.rs` at line 1162.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Preserve time uncertainty and separate ordering hint from authoritative domain event order.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Hybrid clock evidence contract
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

**Proposed; NotRun.** Two fixtures disagree on wall time but have distinct logical causality; preserve time uncertainty as metadata and do not reorder authoritative owner history.
