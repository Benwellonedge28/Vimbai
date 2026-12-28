<!-- Priority inversion evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the priority inversion fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/fairness/priority_inversion.rs` at line 529.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Apply bounded inheritance only to runnable permit holders needed by waiting work; restore original priority on release.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Priority inversion evidence contract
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

**Proposed; NotRun.** A mock background holder blocks a foreground task; expose the holder's observed wait as a priority inversion without inventing a resource winner or mutating either task.
