<!-- Retry classification evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the retry classification fixture-facing evidence and scoped result shape for runtime. The pinned owner design declares `src/durable_execution/retry_classification.rs` at line 613.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Retry only a definite pre-effect failure or via identical authorized idempotency key on a capable owner after reconciliation.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Retry classification evidence contract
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

**Proposed; NotRun.** Distinguish a known refused synthetic attempt from an interrupted one with unknown outcome; preserve readback required instead of marking safe replay on the latter.
