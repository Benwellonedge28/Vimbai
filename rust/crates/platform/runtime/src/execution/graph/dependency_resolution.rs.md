<!-- Dependency resolution evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the dependency resolution fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/execution/graph/dependency_resolution.rs` at line 448.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Release a node only when every declared prerequisite is complete or its explicitly modeled alternative branch succeeded.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Dependency resolution evidence contract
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

**Proposed; NotRun.** A ready step independent of missing predecessor can still be represented; the dependent step stays pending and cannot inherit success from a sibling fixture.
