<!-- Task scope evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the task scope fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/structured/task_scope.rs` at line 505.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Tie borrowed data lifetime to child join; a scope exit policy never permits borrowed state in a detached task.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Task scope evidence contract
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

**Proposed; NotRun.** Two synthetic task scopes reuse the display label X; a local projection for scope 1 must not merge scope 2 observations into it.
