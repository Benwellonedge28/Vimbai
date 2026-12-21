<!-- Event identity binding evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the event identity binding fixture-facing evidence and scoped result shape for database. The pinned owner design declares `src/event_binding/event_identity_binding.rs` at line 2576.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Repeated local mock report with the same original event identity stays one event, while same title on another identity stays distinct.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Event identity binding evidence contract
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

**Proposed; NotRun.** Repeated local mock report with the same original event identity stays one event, while same title on another identity stays distinct.
