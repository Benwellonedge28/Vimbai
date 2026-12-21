# Ownership

This file owns the batch dispatch contract for Api Server `batches`. The planned target `src/batches/batch_dispatch.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3684.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Configuration visibility is not authority and health samples are not observed service readiness. Preserve per-item batch outcomes and separately record pending or unknown. For batch dispatch, use the approved route and operation registry; no caller-supplied destinations or arbitrary payload execution. Registered state is not actual readiness.

Dispatch only admitted typed items to their named owner and preserve per-item outcomes, including interruptions. Never reroute rejected or unresolved items to another owner.

# Integration

```text
authorized operational intent and independently observed evidence
   ↓
batch dispatch
   ↓
scoped monitoring and administrative projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible batch dispatch work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `PartialBatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `object_scope`, `status_kind`, `subject_ref`, `evidence_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Dispatch three synthetic administrative items: one admitted owner success, one denied before owner call, one interrupted awaiting owner result. Assert calls only for admitted items and distinct outcomes.

Shared acceptance context: Apply [A06](../../API-SERVER-ACCEPTANCE-175.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
