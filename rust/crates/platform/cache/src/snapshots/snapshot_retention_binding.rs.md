<!-- Snapshots / snapshot retention binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the snapshot retention binding contract for Cache `snapshots`. The planned target `src/snapshots/snapshot_retention_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1676.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For snapshot retention binding, pin the original scope and checkpoint. Stage incomplete or incompatible data; restored derived copies do not establish authority, freshness or writer eligibility. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Snapshots / snapshot retention binding
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible snapshot retention binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/snapshots/snapshot_retention_binding.rs, use an isolated fixture for this contract: For snapshot retention binding, pin the original scope and checkpoint. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
