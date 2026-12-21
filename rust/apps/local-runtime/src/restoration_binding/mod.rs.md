# Ownership

This file owns the restoration binding module surface contract for Local Runtime `restoration_binding`. The planned target `src/restoration_binding/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1467.

Exact owning design pin: [rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:1467](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1467).

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. Expose the mapped local interfaces: `activation.rs`, `authorisation_binding.rs`, `compatibility_binding.rs`, `decryption_binding.rs`, `discovery.rs`, `manifest_validation.rs`, `restore_binding.rs`, `rollback.rs`, `source.rs`, `staging.rs`, `verification.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Restoration facade reports source archive, independent protection and current authorization status separately; staged copy cannot become authoritative writer. Direct owner-local child contracts: `activation.rs.md`, `authorisation_binding.rs.md`, `compatibility_binding.rs.md`, `decryption_binding.rs.md`, `discovery.rs.md`, `manifest_validation.rs.md`, `restore_binding.rs.md`, `rollback.rs.md`, `source.rs.md`, `staging.rs.md`, `verification.rs.md`.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
restoration binding module surface
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible restoration binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy archive readback status complete but current writer qualification absent. Report staged, no writer activation.

Original acceptance trace: `rust/apps/local-runtime/LOCAL-RUNTIME-ACCEPTANCE-176.md#l03`. This is design qualification only; execution and owner acceptance remain NotRun.
