<!-- Assignments scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns assignments scoped read and explicit coverage. The pinned owner design declares `src/endpoints/transport/fleet/assignments.rs` at line 2076.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

A planned assignment is not observation of actual vehicle usage.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Assignments scoped read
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

**Proposed; NotRun.** Assigned vehicle with no observed use remains planned.
