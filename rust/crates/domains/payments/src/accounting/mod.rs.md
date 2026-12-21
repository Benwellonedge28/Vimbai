# Ownership

This file owns the accounting module surface contract for Payments `accounting`. The planned target `src/accounting/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1607.


Exact planned placement: [pinned master](../../PAYMENTS-DESIGN.md) at source line 1607; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Qualify Accounting recognition separately from recorded payment. Ledger Services confirms durable posting; checksum, totals and route status are not authentic owner effects. Review exceptions with scope and independent receipt. Expose declared child interfaces: `account_purpose_binding.rs`, `accounting_context.rs`, `facts/`, `payment_dimension_binding.rs`, `provider_dimension_binding.rs`, `recognition/`, `verification/`. Import is inert and cannot approve or move money.

Reconciliation rule: Preserve the lineage from payment observation to proposed accounting facts and independent ledger verification, without conflating a returned accounting context with posting.

# Integration

```text
source event receipts and current Accounting approval
   ↓
accounting module surface
   ↓
qualified fact and ledger reconciliation
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ReceiptMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `AccountingFactRef`, `JournalIntentRef`, `LedgerReceipt`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): A synthetic payment has an accounting context and proposed fact but no verified ledger receipt; display proposed and leave posted status unresolved.

Apply [S](../../PAYMENTS-ACCEPTANCE-158.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
