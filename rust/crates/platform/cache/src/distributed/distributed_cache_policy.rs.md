# Ownership

This file owns the distributed cache policy contract for Cache `distributed`. The planned target `src/distributed/distributed_cache_policy.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at pinned source line 2047.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For distributed cache policy, link the distributed record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Changing replica availability must not admit derived entries built under a retired source edition or extend their expiry.

# Integration

```text
verified cache snapshot and original source references
   ↓
distributed cache policy
   ↓
restart, migration and scoped read-through
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible distributed cache policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Present a still-fresh-by-clock replica from retired edition 4 with region A unavailable. Region B may use a current source read, not the old value.

Original acceptance context: Apply [C06](../../CACHE-ACCEPTANCE-170.md#c06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
