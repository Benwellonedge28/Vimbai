# Ownership

This file owns the recovery module surface contract for Local Runtime `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1487.

Exact repository placement verified against pinned master line 1487; planned design only, not implementation evidence.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. Expose the mapped local interfaces: `instance_recovery.rs`, `interrupted_restore.rs`, `interrupted_shutdown.rs`, `interrupted_startup.rs`, `interrupted_upgrade.rs`, `ledger_verification_binding.rs`, `recovery_report.rs`, `recovery_state.rs`, `restricted_mode.rs`, `security_recovery_binding.rs`, `startup_recovery.rs`, `storage_recovery_binding.rs`. Loading a module does not activate permissions or change durable state.

Reconciliation rule: Expose recovery state, interrupted operation descriptors, and qualified owner outcome references without performing recovery or implying state changes.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
recovery module surface
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveUnverified`, `OperationUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_id`, `book_id`, `original_operation_id`, `writer_epoch`, `sync_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic desktop report interrupted during startup has a recovery report but no outcome confirmation; preserve interrupted and unresolved.

Apply [L03](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
