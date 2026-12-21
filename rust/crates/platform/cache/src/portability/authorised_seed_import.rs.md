# Ownership

This file owns the authorised seed import contract for Cache `portability`. The planned target `src/portability/authorised_seed_import.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2840.

Exact owning design pin: [rust/crates/platform/cache/CACHE-DESIGN.md:2840](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L2840).

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For authorised seed import, link the portability record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

**File-specific invariant:** Seed import keeps candidate cache records staged until exact current owner-supplied scope and provenance qualification. Missing result cannot publish entries or mutate source.

# Integration

```text
verified cache snapshot and original source references
   ↓
authorised seed import
   ↓
restart, migration and scoped read-through
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible authorised seed import work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C06](../../CACHE-ACCEPTANCE-170.md#c06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy cache seed includes candidate K2 with missing scope qualification while K1 active. K2 staged, K1 unchanged, no source writes.

Original acceptance trace: `rust/crates/platform/cache/CACHE-ACCEPTANCE-170.md#c06`. This is design qualification only; execution and owner acceptance remain NotRun.
