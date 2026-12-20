<!-- Cache compatibility validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility validation contract for Cache `portability`. The planned target `src/portability/compatibility_validation.rs` appears in the pinned master at source line 2842.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For compatibility validation, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Cache compatibility validation
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible compatibility validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archive checksum passes but original source edition is retired: keep quarantined or discard derived entry; do not extend its freshness or reissue any financial write. Separately verify this compatibility validation read model reports unavailable rather than making an unqualified owner result appear complete.
