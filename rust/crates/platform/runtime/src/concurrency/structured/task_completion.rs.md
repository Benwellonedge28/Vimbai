<!-- Task completion evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the task completion fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/structured/task_completion.rs` at line 508.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Record result and release permit in distinct lifecycle steps; retries of cleanup do not emit another business effect.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Task completion evidence contract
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

**Proposed; NotRun.** A task's terminal local result and its optional independent owner receipt remain separate; a normal local finish with no receipt is not a committed operation.
