<!-- Energy Reconciliation scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns energy reconciliation scoped read and explicit coverage. The pinned owner design declares `src/endpoints/transport/energy/energy_reconciliation.rs` at line 2131.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Measured source amounts need comparable dimensions and explicit units.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Energy Reconciliation scoped read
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

**Proposed; NotRun.** Equal numerals for litres and kilowatt-hours are incomparable, not matched.
