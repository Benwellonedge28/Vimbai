<!-- Idempotency / idempotency verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the idempotency verification contract for Cache `idempotency`. The planned target `src/idempotency/idempotency_verification.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1934.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For idempotency verification, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Idempotency / idempotency verification
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible idempotency verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/idempotency/idempotency_verification.rs, use an isolated fixture for this contract: For idempotency verification, preserve precise evidence ownership and scope, and sanitize observations. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
