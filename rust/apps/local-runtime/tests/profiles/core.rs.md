<!-- Core isolated qualification test; planned design only, no implementation claimed. -->

# Ownership

This file owns core isolated qualification test and explicit coverage. The pinned owner design declares `tests/profiles/core.rs` at line 2947.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

A core profile exposes its configured features without enabling omitted optional services.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Core isolated qualification test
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

**Proposed; NotRun.** One declared local service and one omitted optional retain distinct states.
