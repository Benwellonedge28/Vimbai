# Ownership

This file owns the dispatch module surface contract for Api Server `dispatch`. The planned target `src/dispatch/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3327.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. Expose only mapped local interfaces: `application_invocation.rs`, `dispatch_verification.rs`, `operation_context_binding.rs`, `operation_dispatcher.rs`, `operation_reference.rs`, `operation_resolution.rs`, `operation_result_binding.rs`. Imports perform no work and confer no authority.

Dispatch owns routing and result translation, not evidence of ledger application.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
dispatch module surface
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible dispatch module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Commit once in inert owner fixture and drop first reply. Dispatch looks up exact original ID and returns same receipt without invoking another write; cancellation does not erase confirmed result.

Shared acceptance context: Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
