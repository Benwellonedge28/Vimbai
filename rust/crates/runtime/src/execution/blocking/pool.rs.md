<!-- Pool evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the pool fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/execution/blocking/pool.rs` at line 478.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Reserve a slot before dispatch and release it only after the worker returns, even after cancellation is requested.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Pool evidence contract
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

**Proposed; NotRun.** A local pool of one executing and two waiting reports queue pressure separately from terminal work; increasing the fixture limit must not invent success for waiting values.
