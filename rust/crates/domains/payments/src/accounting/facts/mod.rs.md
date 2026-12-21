# Ownership

This file owns the accounting / facts module surface contract for Payments `accounting/facts`. The planned target `src/accounting/facts/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1614.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Qualify Accounting recognition separately from recorded payment. Ledger Services confirms durable posting; checksum, totals and route status are not authentic owner effects. Review exceptions with scope and independent receipt. Expose declared child interfaces: `card_capture_fact.rs`, `cash_payment_fact.rs`, `chargeback_fact.rs`, `incoming_payment_fact.rs`, `mobile_payment_fact.rs`, `outgoing_payment_fact.rs`, `provider_fee_fact.rs`, `refund_fact.rs`, `reserve_release_fact.rs`, `reserve_withholding_fact.rs`, `reversal_fact.rs`, `settlement_fact.rs`. Import is inert and cannot approve or move money.

Cash receipt facts and fee facts retain separate source references; a fact record never acts as a committed journal.

# Integration

```text
source event receipts and current Accounting approval
   ↓
accounting / facts module surface
   ↓
qualified fact and ledger reconciliation
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible accounting / facts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ReceiptMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `AccountingFactRef`, `JournalIntentRef`, `LedgerReceipt`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Given a confirmed synthetic cash receipt P1 USD20 and distinct provider fee F1 USD3, enumerate two typed facts; neither has a posted receipt or a new journal.

Apply [S](../../../PAYMENTS-ACCEPTANCE-158.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
