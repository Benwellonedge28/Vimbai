<!-- Coverage scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns coverage scoped read and explicit coverage. The pinned owner design declares `src/endpoints/insurance/coverage.rs` at line 1723.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Keep recorded coverage and its effective period distinct from settlement decisions.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Coverage scoped read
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

**Proposed; NotRun.** Two periods have limits 100 and 200; earlier edition shows 100 only and no settlement status.
