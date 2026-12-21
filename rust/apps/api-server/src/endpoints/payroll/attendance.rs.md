<!-- Attendance scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns attendance scoped read and explicit coverage. The pinned owner design declares `src/endpoints/payroll/attendance.rs` at line 1688.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Scheduled shifts are independent from approved observation of attendance.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Attendance scoped read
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

**Proposed; NotRun.** With two shifts and one attendance record, show one observed and one unknown.
