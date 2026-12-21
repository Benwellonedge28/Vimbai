# Ownership

This file owns the refunds module surface contract for Taxation `refunds`. The planned target `src/refunds/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2032.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Expired or disputed obligation status does not prove adjudication. Payments received, externally confirmed, applied and recognized are independent. Refund, correction or penalty candidates are inert; no actual remittance, appeal or filing is executed. Preserve original assessed amounts and explicit signed delta. Expose mapped local interfaces: `partial_refund.rs`, `refund_approval.rs`, `refund_assessment.rs`, `refund_context.rs`, `refund_entitlement.rs`, `refund_interest.rs`, `refund_offset.rs`, `refund_receipt_binding.rs`, `refund_reconciliation.rs`, `refund_rejection.rs`, `refund_request.rs`, `refund_submission.rs`. Importing them does not activate policy or perform an external action.

Supplied refund request, approval and receipt observations are distinct and preserve source identity.

# Integration

```text
qualified original assessed records and owner receipts
   ↓
refunds module surface
   ↓
reconciled assessment movements and case review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible refunds module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `ApplicationUnknown`, `AdjustmentDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AssessmentId`, `OriginalOperationId`, `Currency`, `ExactAmount`, `SettlementRef`, `ApplicationRef`, `AdjustmentRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A request for 15 has no verified approval or receipt; report request amount without increasing observed cash.

Apply [F](../../TAXATION-ACCEPTANCE-162.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
