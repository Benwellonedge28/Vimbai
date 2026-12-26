<!-- Contention evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contention fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/contention.rs` at line 499.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Measure wait per named resource class without logging tenant payload; contention can defer work but cannot change admitted semantics.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Contention evidence contract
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

**Proposed; NotRun.** Measure lock wait separately from useful work. With one held lock and two queued tasks, report both queued and neither as executing before the holder releases.
