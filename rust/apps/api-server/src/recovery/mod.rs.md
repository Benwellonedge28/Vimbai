# Ownership

This file owns the recovery module surface contract for Api Server `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 3814.

Exact planned placement: [pinned master](../../API-SERVER-DESIGN.md) at source line 3814; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. Expose only mapped local interfaces: `commitment_resolution.rs`, `dependency_recovery.rs`, `interrupted_request.rs`, `operation_resolution.rs`, `recovery_context.rs`, `recovery_verification.rs`, `response_recovery.rs`, `restart_reconciliation.rs`, `uncertain_outcome.rs`. Imports perform no work and confer no authority.

Reconciliation rule: Recovery facade preserves original operation reference and observed result grade independently of any current user request. Direct child contracts: `commitment_resolution.rs`, `dependency_recovery.rs`, `interrupted_request.rs`, `operation_resolution.rs`, `recovery_context.rs`, `recovery_verification.rs`, `response_recovery.rs`, `restart_reconciliation.rs`, `uncertain_outcome.rs`.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
recovery module surface
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture contains two operation references, a historical receipt for only one, and an interrupted response; report exact per-ID states.

Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
