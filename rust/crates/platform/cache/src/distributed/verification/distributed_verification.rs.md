<!-- Cache distributed verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed verification contract for Cache `distributed/verification`. The planned target `src/distributed/verification/distributed_verification.rs` appears in the pinned master at source line 2079.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For distributed verification, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Cache distributed verification
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible distributed verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archive checksum passes but original source edition is retired: keep quarantined or discard derived entry; do not extend its freshness or reissue any financial write. Separately verify this distributed verification read model reports unavailable rather than making an unqualified owner result appear complete.
