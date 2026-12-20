<!-- Compensation scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns compensation scoped read and explicit coverage. The pinned owner design declares `src/endpoints/payroll/compensation.rs` at line 1687.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

A compensation edition is linked by effective date rather than display rank.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Compensation scoped read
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

**Proposed; NotRun.** A future rate remains proposed at the current cutoff and does not replace current evidence.
