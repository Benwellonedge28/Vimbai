# Ownership

This file owns the content location contract for Local Runtime `storage_binding/content`. The planned target `src/storage_binding/content/content_location.rs` appears in the [pinned master](../../../LOCAL-RUNTIME-DESIGN.md) at source line 1124.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. For content location, carry storage binding / content data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
content location
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible content location work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveUnverified`, `OperationUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_id`, `book_id`, `original_operation_id`, `writer_epoch`, `sync_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [L03](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md#L1124) declares this planned module, not an active implementation. Extend [L03](../../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) using isolated synthetic fixtures only.

After restart locate exact content generation for scoped receipt. Equal relative path in restored directory cannot substitute original bytes.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
