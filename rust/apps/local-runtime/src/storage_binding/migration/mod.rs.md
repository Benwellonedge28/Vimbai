# Ownership

This file owns the storage binding / migration module surface contract for Local Runtime `storage_binding/migration`. The planned target `src/storage_binding/migration/mod.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 1128.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. Expose the mapped local interfaces: `legacy_store_binding.rs`, `migration_status.rs`, `schema_binding.rs`. Loading a module does not activate permissions or change durable state.

Migration descriptor retains original and proposed schema edition with explicit progress.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
storage binding / migration module surface
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible storage binding / migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveUnverified`, `OperationUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_id`, `book_id`, `original_operation_id`, `writer_epoch`, `sync_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture schema 3 currently observed and schema 4 proposed, outcome pending; show both editions and pending.

Apply [L03](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
