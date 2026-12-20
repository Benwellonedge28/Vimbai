<!-- Capacity scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns capacity scoped read and explicit coverage. The pinned owner design declares `src/endpoints/transport/passengers/capacity.rs` at line 2101.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Passenger occupancy is independent from configured capacity.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Capacity scoped read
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

**Proposed; NotRun.** Capacity 50 with unavailable observation is not occupancy zero.
