<!-- Compatibility / compatibility verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility verification contract for Cache `compatibility`. The planned target `src/compatibility/compatibility_verification.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2929.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated by this companion.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For compatibility verification, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. Cache values are derived. Stale, inaccessible, missing and verified zero are different outcomes; only the authorized owner can qualify an authoritative result.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Compatibility / compatibility verification
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible compatibility verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For compatibility verification, preserve precise evidence ownership and scope, and sanitize observations. The latter must retain prior qualified state and cannot grant authority.
