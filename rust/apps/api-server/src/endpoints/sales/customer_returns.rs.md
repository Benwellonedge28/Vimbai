<!-- Customer Returns scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns customer returns scoped read and explicit coverage. The pinned owner design declares `src/endpoints/sales/customer_returns.rs` at line 1958.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Requested return, received stock and recognized credit are independent.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Customer Returns scoped read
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

**Proposed; NotRun.** Five requested and three received yield a three-unit receipt observation and no assumed credit.
