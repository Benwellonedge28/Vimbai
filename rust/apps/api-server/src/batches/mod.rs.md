# Ownership

This file owns the batches module surface contract for Api Server `batches`. The planned target `src/batches/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3680.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Configuration visibility is not authority and health samples are not observed service readiness. Preserve per-item batch outcomes and separately record pending or unknown. Expose only mapped local interfaces: `batch_context.rs`, `batch_dispatch.rs`, `batch_operation_binding.rs`, `batch_progress.rs`, `batch_receipt.rs`, `batch_recovery.rs`, `batch_request.rs`, `batch_validation.rs`, `item_identity_binding.rs`, `item_outcome_binding.rs`. Imports perform no work and confer no authority.

Batch dispatch, scoped receipt recovery and summary projection are separate facade paths. Import authorizes no work and summary cannot flatten heterogeneous results.

# Integration

```text
authorized operational intent and independently observed evidence
   ↓
batches module surface
   ↓
scoped monitoring and administrative projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible batches module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `PartialBatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `object_scope`, `status_kind`, `subject_ref`, `evidence_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Run a three-item eligible administrative batch with applied, denied and owner-unknown outcomes; the facade returns three rows, one qualified receipt and no overall success.

Shared acceptance context: Apply [A06](../../API-SERVER-ACCEPTANCE-175.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
