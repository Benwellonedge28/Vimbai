# Ownership

This file owns the refunds module surface contract for Payments `refunds`. The planned target `src/refunds/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at pinned source line 1329.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

A dispute or reversal authorizes no movement. Link original receipt, preserve history and verify amount/currency. Refund requested, externally confirmed and applied separately; preserve unresolved amount and do not mutate past receipts. Expose declared child interfaces: `accounting_binding.rs`, `failed_refund.rs`, `full_refund.rs`, `multiple_refunds.rs`, `original_payment_binding.rs`, `partial_refund.rs`, `refund_component.rs`, `refund_confirmation.rs`, `refund_eligibility.rs`, `refund_identity.rs`, `refund_reason.rs`, `refund_reconciliation.rs`, `refund_registry.rs`, `refund_request_record.rs`, `refund_reversal.rs`, `refundable_amount.rs`. Import is inert and cannot approve or move money.

Refund request, provider-confirmed refund, and ledger effect remain independent, all referencing original receipt identity.

# Integration

```text
qualified disputes and original payment observations
   ↓
refunds module surface
   ↓
reviewed corrective evidence and Accounting candidates
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible refunds module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `RefundUnverified`, `AmountConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CorrectionId`, `OriginalPaymentId`, `SourceReceipt`, `ApprovalRef`, `Currency`, `ExactAmount`, `DisputeState`, `FinalEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Request USD 25 against USD 100 then ingest the same confirmation twice. Before confirmation show pending; after it retain one original-linked refund and no invented ledger posting.

Original acceptance context: Apply [Q](../../PAYMENTS-ACCEPTANCE-158.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
