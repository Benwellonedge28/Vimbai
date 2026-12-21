# Ownership

This file owns the documents module surface contract for Payments `documents`. The planned target `src/documents/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at source line 1716.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Preserve source bytes by reference, stable source identity, provenance, exact amounts and currency basis. Parse partial and invalid inputs explicitly. External FX observations do not authorize conversion or prove settlement. Expose declared child interfaces: `bank_transfer_receipt_binding.rs`, `cash_receipt_binding.rs`, `chargeback_notice_binding.rs`, `document_verification_binding.rs`, `mobile_money_receipt_binding.rs`, `payment_receipt_binding.rs`, `payment_voucher_binding.rs`, `reconciliation_report_binding.rs`, `refund_receipt_binding.rs`, `remittance_advice_binding.rs`, `settlement_statement_binding.rs`, `terminal_receipt_binding.rs`. Import is inert and cannot approve or move money.

Receipt and statement document bindings preserve identity of the specific observation; matching document amounts do not confer verification on unrelated observations.

# Integration

```text
qualified original receipts, sources and approved intake
   ↓
documents module surface
   ↓
immutable reviewed payment observations
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible documents module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IntakeIncomplete`, `UnknownCurrency`, `SourceConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecordId`, `SourceRowId`, `ScopedProviderRef`, `ExactAmount`, `Currency`, `RateRef`, `ObservedAt`, `SourceEvidence`, `ReviewStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Attach synthetic document D1 to payment P1 USD20; P2 also USD20. P1 retains D1, P2 has no attached receipt and neither gains settlement solely from document attachment.

Apply [M](../../PAYMENTS-ACCEPTANCE-158.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
