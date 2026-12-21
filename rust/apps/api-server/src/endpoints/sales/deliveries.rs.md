<!-- Deliveries scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns deliveries scoped read and explicit coverage. The pinned owner design declares `src/endpoints/sales/deliveries.rs` at line 1957.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Estimated and observed delivery dates contain independent evidence.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Deliveries scoped read
   ↓
Scoped app result and isolated test harness
~~~

# Scalability

Bound workload and retain explicit incomplete coverage rather than infer complete.

# Determinism

Freeze scoped owner, fixture cut and edition before each comparison.

# Resource safety

Use local synthetic records and safe Rust; route no external effects or writes.

# Errors

Distinguish unsupported operation, insufficient evidence, incomplete and observed state.

# Serialization

Preserve scoped references, source edition and observation state; retain numeric precision where declared.

# Testing

**Proposed; NotRun.** Passed expected date with missing receipt yields missed estimate and no observed delivery.
