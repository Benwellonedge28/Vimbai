<!-- Api Parity isolated qualification test; planned design only, no implementation claimed. -->

# Ownership

This file owns api parity isolated qualification test and explicit coverage. The pinned owner design declares `tests/parity/api_parity.rs` at line 2963.

# Does not own

This file does not own production mutation, financial execution, rollout or authority changes.

# Invariants

Compare local and app readers at the same source revision and schema.

# Integration

~~~text
Synthetic typed input pinned to an owner edition
   ↓
Api Parity isolated qualification test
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

**Proposed; NotRun.** Two same scoped rows plus absent optional field preserve order, identity and absence across both.
