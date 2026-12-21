<!-- Local Request Overhead benchmark; planned design only, no implementation claimed. -->

# Ownership

This file owns local request overhead benchmark and explicit coverage. The pinned owner design declares `benches/local_request_overhead.rs` at line 3075.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Separate measured adapter overhead from fixture-source waiting.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Local Request Overhead benchmark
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

**Proposed; NotRun.** Report adapter and source-wait times independently for ready and waiting source fixtures.
