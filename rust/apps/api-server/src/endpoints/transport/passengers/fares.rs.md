<!-- Fares scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns fares scoped read and explicit coverage. The pinned owner design declares `src/endpoints/transport/passengers/fares.rs` at line 2102.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Keep exact tariff edition and currency without implying collection.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Fares scoped read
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

**Proposed; NotRun.** Amounts match across two tariff editions but return only pinned edition and no receipt.
