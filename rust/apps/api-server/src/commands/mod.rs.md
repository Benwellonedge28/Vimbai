# Ownership

This file owns the commands module surface contract for Api Server `commands`. The planned target `src/commands/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3362.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. Expose only mapped local interfaces: `command_context.rs`, `command_dispatch.rs`, `command_outcome.rs`, `command_preconditions.rs`, `command_receipt.rs`, `command_request.rs`, `command_validation.rs`. Imports perform no work and confer no authority.

The command facade routes typed validation, receipt lookup and result projection separately; validation cannot manufacture owner commitment.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
commands module surface
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible commands module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic authorized draft request passes validation while the owner's operation outcome remains unknown. The facade shows both states without fabricating an applied receipt.

Shared acceptance context: Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
