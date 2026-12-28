<!-- Execution state evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution state fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/durable_execution/execution_state.rs` at line 607.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Persist Admitted, Claimed, Issued, OutcomeUnknown, and owner-evidenced terminal outcomes; never demote known committed to retryable.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Execution state evidence contract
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

**Proposed; NotRun.** Treat resume-pending and verified completed as different even when task disposition text matches. The observation must show one pending state and retain original evidence.
