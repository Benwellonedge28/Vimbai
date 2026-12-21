<!-- Restart isolated qualification test; planned design only, no implementation claimed. -->

# Ownership

This file owns restart isolated qualification test and explicit coverage. The pinned owner design declares `tests/lifecycle/restart.rs` at line 2928.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Restart preserves prior durable edition and independently reevaluates readiness.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Restart isolated qualification test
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

**Proposed; NotRun.** Restart after confirmed edition three and requested draft four; durable remains three.
