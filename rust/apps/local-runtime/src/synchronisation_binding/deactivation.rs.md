# Ownership

This file owns the deactivation contract for Local Runtime `synchronisation_binding`. The planned target `src/synchronisation_binding/deactivation.rs` appears in the [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1255.


Exact planned placement: [pinned master](../../LOCAL-RUNTIME-DESIGN.md) at source line 1255; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

Power loss, restore and offline sync preserve provisional work without activating it. Verify actual contents, links and current authority; only owner receipt can prove commitment. For deactivation, carry synchronisation binding data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Reconciliation rule: A proposed deactivation descriptor is separate from the observed status of existing draft records.

# Integration

```text
verified archive, scoped command and durable owner references
   ↓
deactivation
   ↓
isolated restore and separately approved writer activation
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible deactivation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveUnverified`, `OperationUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_id`, `book_id`, `original_operation_id`, `writer_epoch`, `sync_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Fixture D1 deactivation requested and two draft records pending; report request and two pending, not discarded.

Apply [L03](../../LOCAL-RUNTIME-ACCEPTANCE-176.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
