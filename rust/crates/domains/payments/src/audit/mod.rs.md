# Ownership

This file owns the audit module surface contract for Payments `audit`. The planned target `src/audit/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 2177.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Qualify Accounting recognition separately from recorded payment. Ledger Services confirms durable posting; checksum, totals and route status are not authentic owner effects. Review exceptions with scope and independent receipt. Expose declared child interfaces: `accounting_evidence.rs`, `allocation_evidence.rs`, `audit_binding.rs`, `dispute_evidence.rs`, `historical_provenance.rs`, `participant_evidence.rs`, `payment_record_evidence.rs`, `provider_event_evidence.rs`, `reconciliation_evidence.rs`, `refund_evidence.rs`, `settlement_evidence.rs`, `terminal_evidence.rs`, `verification_evidence.rs`. Import is inert and cannot approve or move money.

Payment observation, allocation evidence, settlement evidence and journal evidence remain independently addressable; absence of any one is not proof of that effect.

# Integration

```text
source event receipts and current Accounting approval
   ↓
audit module surface
   ↓
qualified fact and ledger reconciliation
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible audit module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ReceiptMismatch`, `PostingUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `AccountingFactRef`, `JournalIntentRef`, `LedgerReceipt`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Audit fixture has receipt P1 and allocation A1 but no ledger or settlement receipt. Audit view reports those two evidence links only and unresolved accounting and settlement.

Apply [S](../../PAYMENTS-ACCEPTANCE-158.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
