# Ownership

This file owns the strategies module surface contract for Cache `strategies`. The planned target `src/strategies/mod.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at pinned source line 788.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. Expose the mapped local interfaces: `bypass.rs`, `cache_aside.rs`, `immutable_caching.rs`, `negative_caching.rs`, `read_through.rs`, `refresh_ahead.rs`, `snapshot_caching.rs`, `stale_if_error.rs`, `stale_while_revalidate.rs`, `strategy.rs`, `strategy_descriptor.rs`, `strategy_selection.rs`, `strategy_verification.rs`, `write_around.rs`, `write_through_binding.rs`. Importing the module performs no cache population, authoritative write or reference activation.

Strategy selection describes cache lifecycle only and cannot switch from authoritative fallbacks to treating misses as source absence.

# Integration

```text
owning source response and approved cache policy
   ↓
strategies module surface
   ↓
scoped acceleration consumer
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible strategies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Run the same qualified record read with caching off and through supported strategies. All return the original result; cache diagnostics remain distinct.

Original acceptance context: Apply [C01](../../CACHE-ACCEPTANCE-170.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
