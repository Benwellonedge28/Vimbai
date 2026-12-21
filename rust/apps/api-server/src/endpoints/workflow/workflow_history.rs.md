<!-- Workflow History scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns workflow history scoped read and explicit coverage. The pinned owner design declares `src/endpoints/workflow/workflow_history.rs` at line 3243.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Stable event identity and missing coverage are preserved on history reads.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Workflow History scoped read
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

**Proposed; NotRun.** Events 4 and 6 are present; missing 5 remains an explicit gap.
