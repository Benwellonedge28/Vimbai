<!-- Ordering evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the ordering fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/concurrency/ordering.rs` at line 498.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Acquire multi-resource claims in canonical key order or release and retry outside the lock; never wait while holding partial conflicting claims.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Ordering evidence contract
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

**Proposed; NotRun.** Reverse arrival of two equally ranked tasks; stable ordering key must resolve ties without confusing arrival order with finished order.
