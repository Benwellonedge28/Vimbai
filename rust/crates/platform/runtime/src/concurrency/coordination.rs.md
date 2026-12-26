<!-- Coordination evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the coordination fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/coordination.rs` at line 496.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Arbitrate cancellation and completion without making notification arrival order the decision authority; durable evidence prevails.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Coordination evidence contract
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

**Proposed; NotRun.** Two independent participants finish their own step; report group completion only after both required results are present, retaining one pending step if its owner result is unavailable.
