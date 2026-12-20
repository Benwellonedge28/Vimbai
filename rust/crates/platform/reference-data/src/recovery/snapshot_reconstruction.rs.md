<!-- Recovery / snapshot reconstruction; planned design only, no implementation claimed. -->

# Ownership

This file owns the snapshot reconstruction contract for Reference Data `recovery`. The planned target `src/recovery/snapshot_reconstruction.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1745.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected or external action runs here.

# Invariants

Use an atomic or explicitly fenced activation; duplicate retry must not reapply an edition. Matching counts cannot substitute for identity or temporal crosswalk verification. For snapshot reconstruction, pin the original scope and checkpoint. Stage incomplete or incompatible data; restored derived copies do not establish authority, freshness or writer eligibility. Only an edition qualified for the requested owner, scope and cutoff can be used; an alias, staged package or display label cannot replace it.

# Integration

~~~text
qualified versioned records and durable checkpoints
   ↓
Recovery / snapshot reconstruction
   ↓
repository cutover and replay owners
~~~

# Scalability

No semantic limit is imposed on eligible snapshot reconstruction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_id`, `target_id`, `writer_epoch`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for snapshot reconstruction, pin the original scope and checkpoint. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
