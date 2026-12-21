# Ownership

This file owns the encryption binding contract for Local Runtime `backup_binding`. The planned target `src/backup_binding/encryption_binding.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1452.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1452](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1452).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. For encryption binding, carry backup binding data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** A backup descriptor preserves opaque supplied representation reference, encryption-evidence revision and separately supplied owner backup status; evidence reference does not prove successful restore.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
encryption binding
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible encryption binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Synthetic backup descriptors B1 and B2 reference editions R1 and R2 with encryption evidence Unknown and restore NotRun. Round-trip retains both editions without reading content, generating keys or obtaining a backup.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l03`. This is design qualification only; execution and owner acceptance remain NotRun.
