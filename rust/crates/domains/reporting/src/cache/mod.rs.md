# Ownership

This file owns the cache module surface contract for Reporting `cache`. The planned target `src/cache/mod.rs` appears in the [pinned master](../../REPORTING-DESIGN.md) at source line 2731.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Treat events as input, not audit or execution receipt. Deduplicate by owner+event ID and qualify gap-free watermark. Use cooperative cancellation and resolve lost receipts by original operation; restore does not reactivate writer or recipient permission. Expose only declared child interfaces: `cache_freshness.rs`, `cache_invalidation.rs`, `cache_policy_binding.rs`, `cache_scope.rs`, `dashboard_cache_binding.rs`, `dashboard_projection.rs`, `definition_cache_binding.rs`, `incremental_projection.rs`, `materialised_view_binding.rs`, `measure_cache_binding.rs`, `projection_rebuild.rs`, `projection_reconciliation.rs`, `projection_validation.rs`, `projection_watermark.rs`, `report_cache_key.rs`, `report_projection.rs`, `security_context_invalidation.rs`, `snapshot_cache_binding.rs`. Import does not render, publish, transmit or grant access.

# Integration

```text
approved source events and immutable snapshots
   ↓
cache module surface
   ↓
consistent reporting projection, resume and replay
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible cache module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `SourceGap`, `StaleSnapshot`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SnapshotId`, `OwnerSequence`, `Fence`, `Watermark`, `Cursor`, `CommitOrDeliveryReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [K](../../REPORTING-ACCEPTANCE-155.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L2731) declares this planned path. Nothing here asserts implemented behavior. Extend [K](../../REPORTING-ACCEPTANCE-155.md#k) using only scoped synthetic fixtures:

With report R issued at watermark 7, duplicate event 7 leaves projection unchanged and 9 before 8 yields Incomplete without a qualified watermark 9. Catch-up creates a later revision and never rewrites issued R.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
