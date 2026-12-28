<!-- Memory evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the memory fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/resources/discovery/memory.rs` at line 636.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Use effective container/process budget as well as machine capacity and flag unavailable measurements.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Memory evidence contract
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

**Proposed; NotRun.** Compare supported memory capability to measured pressure at the same fixture cut. Capability is not a measurement and cannot replace unavailable pressure.
