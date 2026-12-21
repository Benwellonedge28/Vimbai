# Ownership

This file owns the backup request contract for Local Runtime `backup_binding`. The planned target `src/backup_binding/backup_request.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1446.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. For backup request, preserve scoped original identity and verified checkpoints. Resolve uncertain writes via independent durable owner outcomes; recovered data does not confer current write authority.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
backup request
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible backup request work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1446) declares this planned module, not an active implementation. Extend [L03](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) using isolated synthetic fixtures only.

Lose caller reply after owner backup commit. Reuse original request ID and return same receipt or unknown; do not create second capture.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
