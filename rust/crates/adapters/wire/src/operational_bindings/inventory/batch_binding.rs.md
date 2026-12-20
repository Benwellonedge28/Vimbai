<!-- Batch binding evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the batch binding fixture-facing evidence and scoped result shape for wire. The pinned owner design declares `src/operational_bindings/inventory/batch_binding.rs` at line 2227.

# Does not own

This file does not own external effects, evidence creation for other owners, or execution readiness.

# Invariants

Two described lots share display text but have different original IDs; produce independent batch projections, with unknown coverage attached only to the affected batch.

# Integration

~~~text
Synthetic local records and fixed declared owner-observation fixtures
   ↓
Batch binding evidence contract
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

**Proposed; NotRun.** Two described lots share display text but have different original IDs; produce independent batch projections, with unknown coverage attached only to the affected batch.
