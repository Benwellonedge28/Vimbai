<!-- Idempotency / invalidation idempotency; planned design only, no implementation claimed. -->

# Ownership

This file owns the invalidation idempotency contract for Cache `idempotency`. The planned target `src/idempotency/invalidation_idempotency.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1928.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For invalidation idempotency, preserve raw source reference and declared units or code namespace. Distinguish unknown, ambiguous, unsupported and confirmed unmapped instead of choosing a default. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Idempotency / invalidation idempotency
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible invalidation idempotency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/idempotency/invalidation_idempotency.rs, use an isolated fixture for this contract: For invalidation idempotency, preserve raw source reference and declared units or code namespace. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
