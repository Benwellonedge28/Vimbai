# Ownership

This file owns the resilience module surface contract for Cache `resilience`. The planned target `src/resilience/mod.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2222.

Exact planned placement: [pinned master](../../CACHE-DESIGN.md) at source line 2222; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. Expose the mapped local interfaces: `backend_unavailable.rs`, `bulkhead_binding.rs`, `cache_bypass.rs`, `circuit_breaker_binding.rs`, `cold_cache_recovery.rs`, `degraded_cache.rs`, `failure_classification.rs`, `resilience_verification.rs`, `source_unavailable.rs`, `stale_fallback_policy.rs`, `tier_failover.rs`. Importing the module performs no cache population, authoritative write or reference activation.

Reconciliation rule: Cache resilience summary exposes source availability, cached edition and unresolved result classifications separately, not authoritative fallback state. Direct child contracts: `backend_unavailable.rs`, `bulkhead_binding.rs`, `cache_bypass.rs`, `circuit_breaker_binding.rs`, `cold_cache_recovery.rs`, `degraded_cache.rs`, `failure_classification.rs`, `resilience_verification.rs`, `source_unavailable.rs`, `stale_fallback_policy.rs`, `tier_failover.rs`.

# Integration

```text
verified cache snapshot and original source references
   ↓
resilience module surface
   ↓
restart, migration and scoped read-through
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible resilience module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock source unavailable and cache A rev1 available. Show historical cache and source unavailable, not current authoritative A.

Apply [C06](../../CACHE-ACCEPTANCE-170.md#c06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
