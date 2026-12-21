<!-- Conflict plan evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the conflict plan fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/conflict_detection/planning/conflict_plan.rs` at line 1269.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Record a fixture plan naming two conflicts and one omitted due to coverage

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Conflict plan evidence contract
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

**Proposed; NotRun.** Record a fixture plan naming two conflicts and one omitted due to coverage. A plan is never an application receipt.
