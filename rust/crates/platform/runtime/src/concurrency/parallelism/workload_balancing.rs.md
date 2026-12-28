<!-- Workload balancing evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the workload balancing fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/parallelism/workload_balancing.rs` at line 514.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Move runnable work without changing its deadline, operation identity or original resource attribution.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Workload balancing evidence contract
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

**Proposed; NotRun.** Two equally eligible mock workers have queues of 3 and 1. Observe any configured redistribution without moving completed items; a stale pressure snapshot must be marked historical.
