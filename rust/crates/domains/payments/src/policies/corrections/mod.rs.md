# Ownership

This file owns the policies / corrections module surface contract for Payments `policies/corrections`. The planned target `src/policies/corrections/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 2227.

Exact planned location: [pinned master](../../../PAYMENTS-DESIGN.md) line 2227; design only, not implementation or execution evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

A dispute or reversal authorizes no movement. Link original receipt, preserve history and verify amount/currency. Refund requested, externally confirmed and applied separately; preserve unresolved amount and do not mutate past receipts. Expose declared child interfaces: `correction_requirement.rs`, `refund_requirement.rs`, `reversal_requirement.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Correction records retain original observation and successor independently; failed corrections leave original evidence unchanged. Exact direct child contracts: `correction_requirement.rs`, `refund_requirement.rs`, `reversal_requirement.rs`.

# Integration

```text
qualified disputes and original payment observations
   ↓
policies / corrections module surface
   ↓
reviewed corrective evidence and Accounting candidates
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible policies / corrections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `RefundUnverified`, `AmountConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CorrectionId`, `OriginalPaymentId`, `SourceReceipt`, `ApprovalRef`, `Currency`, `ExactAmount`, `DisputeState`, `FinalEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): C1 refers to P1 but successor evidence missing; display P1 plus proposed C1, not replacement.

Apply [Q](../../../PAYMENTS-ACCEPTANCE-158.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
