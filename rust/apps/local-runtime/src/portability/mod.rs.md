# Ownership

This file owns the portability module surface contract for Local Runtime `portability`. The planned target `src/portability/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1533.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1533](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1533).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. Expose the mapped local interfaces: `book_transfer_binding.rs`, `compatibility.rs`, `credential_transfer_policy.rs`, `device_transfer.rs`, `installation_export.rs`, `installation_import.rs`, `path_relocation.rs`, `portable_configuration.rs`, `verification.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Portability facade separates copied data, supported version and current credential/authority qualification; restored copy is not active writer. Direct owner-local child contracts: `book_transfer_binding.rs.md`, `compatibility.rs.md`, `credential_transfer_policy.rs.md`, `device_transfer.rs.md`, `installation_export.rs.md`, `installation_import.rs.md`, `path_relocation.rs.md`, `portable_configuration.rs.md`, `verification.rs.md`.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
portability module surface
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible portability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Synthetic restored package reports data present but owner qualification missing; display staged readback, writer inactive.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l03`. This is design qualification only; execution and owner acceptance remain NotRun.
