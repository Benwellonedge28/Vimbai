<!-- Worker Unavailable isolated qualification test; planned design only, no implementation claimed. -->

# Ownership

This file owns worker unavailable isolated qualification test and explicit coverage. The pinned owner design declares `tests/fault_injection/worker_unavailable.rs` at line 5160.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Missing worker observation cannot qualify queued work as completed.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Worker Unavailable isolated qualification test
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

**Proposed; NotRun.** Report mock job queued while worker unavailable with no completed effect.
