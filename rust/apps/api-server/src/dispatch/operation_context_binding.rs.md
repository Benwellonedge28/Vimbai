# Ownership

This file owns the operation context binding contract for Api Server `dispatch`. The planned target `src/dispatch/operation_context_binding.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3332.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. For operation context binding, validate the applicable dispatch interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Bind resolved principal, Book, operation identity and expected record revision before handoff. An owner handoff must not adopt later ambient selection.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
operation context binding
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible operation context binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Prepare a synthetic Book A draft at revision 4, then change the UI's current Book to B before dispatch. The bound context remains A and revision 4; a retry with reference A and Book B does not create a second operation.

Shared acceptance context: Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
