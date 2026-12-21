# Ownership

This file owns the backup binding module surface contract for Local Runtime `backup_binding`. The planned target `src/backup_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1444.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1444](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1444).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. Expose the mapped local interfaces: `backup_request.rs`, `configuration.rs`, `destination.rs`, `encryption_binding.rs`, `local_destination.rs`, `manifest_binding.rs`, `network_destination.rs`, `progress.rs`, `removable_destination.rs`, `scheduling_binding.rs`, `snapshot_binding.rs`, `verification_binding.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose exactly configuration, backup_request, destination, local_destination, removable_destination, network_destination, snapshot_binding, encryption_binding, manifest_binding, verification_binding, scheduling_binding and progress descriptor interfaces. Catalogue presence does not qualify a backup or restore. Direct owner-local child contracts: `backup_request.rs.md`, `configuration.rs.md`, `destination.rs.md`, `encryption_binding.rs.md`, `local_destination.rs.md`, `manifest_binding.rs.md`, `network_destination.rs.md`, `progress.rs.md`, `removable_destination.rs.md`, `scheduling_binding.rs.md`, `snapshot_binding.rs.md`, `verification_binding.rs.md`.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
backup binding module surface
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible backup binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveUnverified`, `OperationUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_id`, `book_id`, `original_operation_id`, `writer_epoch`, `sync_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L03](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect twelve synthetic entries with backup request observation Staged and restoration result Unknown. Preserve twelve entries and independent statuses without creating, scheduling or transferring a backup.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l03`. This is design qualification only; execution and owner acceptance remain NotRun.
