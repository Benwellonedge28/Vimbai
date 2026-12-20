<!-- Happens before evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the happens before fixture-facing evidence and scoped result shape for offline-sync. The pinned owner design declares `src/causality/comparison/happens_before.rs` at line 1168.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

An exact predecessor link qualifies happens-before without suggesting that unrelated lower timestamps are predecessor proof.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Happens before evidence contract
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

**Proposed; NotRun.** An exact predecessor link qualifies happens-before without suggesting that unrelated lower timestamps are predecessor proof.
