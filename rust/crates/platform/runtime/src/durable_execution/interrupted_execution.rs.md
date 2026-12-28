<!-- Interrupted execution evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interrupted execution fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/durable_execution/interrupted_execution.rs` at line 617.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Recover safely if persistence succeeds but response is lost; stale attempt cannot publish an outcome after takeover.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Interrupted execution evidence contract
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

**Proposed; NotRun.** Disconnect a mock run after a staged step, then recover the staged evidence only. It must not appear in completed work.
