<!-- Preemption evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the preemption fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/parallelism/preemption.rs` at line 517.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Preempt only at a declared safe point; once effect submission starts retain the outcome lookup key.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Preemption evidence contract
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

**Proposed; NotRun.** Pause an eligible low-priority fixture task at its declared checkpoint for another task. Resume at the same cut and preserve prior progress rather than restarting from zero.
