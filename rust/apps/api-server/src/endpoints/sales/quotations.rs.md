<!-- Quotations scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns quotations scoped read and explicit coverage. The pinned owner design declares `src/endpoints/sales/quotations.rs` at line 1953.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Quote edition validity is independent from accepted order creation.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Quotations scoped read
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

**Proposed; NotRun.** The pinned quotation version is returned with validity but without inferred order conversion.
