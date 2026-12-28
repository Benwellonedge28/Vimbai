<!-- Deadlock diagnostics evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the deadlock diagnostics fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/deadlock_diagnostics.rs` at line 500.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Produce a bounded wait-for sample with scope IDs and incomplete markers; diagnostics never forcibly commit or abandon work.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Deadlock diagnostics evidence contract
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

**Proposed; NotRun.** Two mock tasks waiting on each other's fixture resources produce an observed cycle of two task references, not a workload-failed claim or an automatic cancellation.
