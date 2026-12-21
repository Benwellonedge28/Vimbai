<!-- Replica Invalidation typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the replica invalidation contract for Cache `distributed/replication`. The pinned owner design declares `src/distributed/replication/replica_invalidation.rs` at line 2071.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For replica invalidation, pin the original scope and checkpoint. Stage incomplete or incompatible data; restored derived copies do not establish authority, freshness or writer eligibility.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Replica Invalidation typed evidence
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible replica invalidation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Archive checksum passes but original source edition is retired: keep quarantined or discard derived entry; do not extend its freshness or reissue any financial write. For this typed boundary: Use three eligible synthetic rows in two pages for `scope_ref` A. Query the second page using the original `checkpoint_revision`; with explicitly different scope B, return a typed mismatch with no rows. Use a local synthetic fixture; observe no source writes.
