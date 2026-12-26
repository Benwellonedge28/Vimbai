<!-- Task identity evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the task identity fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/distributed/execution/task_identity.rs` at line 970.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Use stable scoped operation identity across relocation and a unique attempt identity for diagnostics.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Task identity evidence contract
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

**Proposed; NotRun.** Two distributed fixture tasks share descriptive text but distinct original IDs. Result lookup must retain two identities with separate terminal evidence.
