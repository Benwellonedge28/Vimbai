# Ownership

This file owns the disputes module surface contract for Payments `disputes`. The planned target `src/disputes/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1376.


Exact planned placement: [pinned master](../../PAYMENTS-DESIGN.md) at source line 1376; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

A dispute or reversal authorizes no movement. Link original receipt, preserve history and verify amount/currency. Refund requested, externally confirmed and applied separately; preserve unresolved amount and do not mutate past receipts. Expose declared child interfaces: `chargebacks/`, `dispute_reason.rs`, `dispute_reference.rs`, `dispute_registry.rs`, `dispute_status.rs`, `disputed_amount.rs`, `disputed_payment.rs`, `evidence/`, `resolution/`. Import is inert and cannot approve or move money.

Reconciliation rule: A dispute reason and disputed amount can be recorded before resolution evidence; a pending dispute must not rewrite the original observed payment.

# Integration

```text
qualified disputes and original payment observations
   ↓
disputes module surface
   ↓
reviewed corrective evidence and Accounting candidates
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible disputes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `RefundUnverified`, `AmountConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CorrectionId`, `OriginalPaymentId`, `SourceReceipt`, `ApprovalRef`, `Currency`, `ExactAmount`, `DisputeState`, `FinalEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Synthetic payment P has dispute D citing amount and reason but no resolution; D stays unresolved and historical P remains unchanged.

Apply [Q](../../PAYMENTS-ACCEPTANCE-158.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
