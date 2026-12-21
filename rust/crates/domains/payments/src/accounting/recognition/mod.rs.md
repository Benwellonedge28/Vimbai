# Ownership

This file owns the accounting / recognition module surface contract for Payments `accounting/recognition`. The planned target `src/accounting/recognition/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1629.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Qualify Accounting recognition separately from recorded payment. Ledger Services confirms durable posting; checksum, totals and route status are not authentic owner effects. Review exceptions with scope and independent receipt. Expose declared child interfaces: `committed_receipt.rs`, `journal_draft_binding.rs`, `recognition_policy_binding.rs`, `recognition_request.rs`, `rejected_receipt.rs`, `reversal_binding.rs`, `uncertain_outcome.rs`. Import is inert and cannot approve or move money.

Receipt projection preserves rejected, committed and uncertain recognition states; an intent reference cannot manufacture a committed ledger receipt.

# Integration

```text
source event receipts and current Accounting approval
   ↓
accounting / recognition module surface
   ↓
qualified fact and ledger reconciliation
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible accounting / recognition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ReceiptMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `AccountingFactRef`, `JournalIntentRef`, `LedgerReceipt`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic approved fact F1 references journal intent J1 but owner receipt is absent. Read projection shows uncertain, and no new journal request is made.

Apply [S](../../../PAYMENTS-ACCEPTANCE-158.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
