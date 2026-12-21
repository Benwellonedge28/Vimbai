# Ownership

This file owns the accounting / verification module surface contract for Payments `accounting/verification`. The planned target `src/accounting/verification/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 1639.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Qualify Accounting recognition separately from recorded payment. Ledger Services confirms durable posting; checksum, totals and route status are not authentic owner effects. Review exceptions with scope and independent receipt. Expose declared child interfaces: `accounting_reconciliation.rs`, `accounting_state_validation.rs`, `committed_amount_validation.rs`, `ledger_reference_validation.rs`. Import is inert and cannot approve or move money.

Verification must check the original operation reference and recorded committed amount independently; amount agreement cannot replace owner proof.

# Integration

```text
source event receipts and current Accounting approval
   ↓
accounting / verification module surface
   ↓
qualified fact and ledger reconciliation
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible accounting / verification module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ReceiptMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `AccountingFactRef`, `JournalIntentRef`, `LedgerReceipt`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For synthetic journal intent J1 USD20, receipt references J2 USD20; verification returns mismatch and J1 remains posting unknown.

Apply [S](../../../PAYMENTS-ACCEPTANCE-158.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
