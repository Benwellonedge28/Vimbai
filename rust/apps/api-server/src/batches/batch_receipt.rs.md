# Ownership

This file owns the batch receipt contract for Api Server `batches`. The planned target `src/batches/batch_receipt.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3689.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Configuration visibility is not authority and health samples are not observed service readiness. Preserve per-item batch outcomes and separately record pending or unknown. For batch receipt, maintain exact currency and amount, original record and scoped receipt kind; only the owner confirms settlement, applied allocation or posting.

A batch summary preserves original scoped child IDs and each independent owner receipt, and cannot be substituted for a missing child receipt.

# Integration

```text
authorized operational intent and independently observed evidence
   ↓
batch receipt
   ↓
scoped monitoring and administrative projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible batch receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `PartialBatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `object_scope`, `status_kind`, `subject_ref`, `evidence_at`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Return one owner's application receipt among three requested items; assert exact item binding and no generated receipt for denied or unknown items.

Shared acceptance context: Apply [A06](../../API-SERVER-ACCEPTANCE-175.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
