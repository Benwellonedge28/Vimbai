<!-- Coordination evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the coordination fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/synchronisation/coordination.rs` at line 522.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Wake waiters after committed state transition and require each waiter to recheck predicate and version.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Coordination evidence contract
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

**Proposed; NotRun.** Peering synthetic participants produce ready and pending outcomes for the same stage. Preserve each outcome and do not claim global readiness.
