# Ownership

This file owns the fees module surface contract for Payments `fees`. The planned target `src/fees/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at pinned source line 1300.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `accounting_binding.rs`, `bank_charge.rs`, `currency_conversion_fee.rs`, `fee_adjustment.rs`, `fee_allocation.rs`, `fee_classification.rs`, `fee_reconciliation.rs`, `fee_reference.rs`, `fee_refund.rs`, `fee_tax_binding.rs`, `interchange_fee_binding.rs`, `merchant_service_fee.rs`, `mobile_money_fee.rs`, `network_fee_binding.rs`, `processing_fee.rs`, `transfer_fee.rs`. Import is inert and cannot approve or move money.

A fee must specify gross basis, exact currency and authoritative evidence; an estimate cannot be netted into a confirmed amount.

# Integration

```text
qualified external observations and accounting/receivables refs
   ↓
fees module surface
   ↓
settlement and allocation evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible fees module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Given gross USD 100 and a projected fee USD 3, display projected net USD 97. Replacing the estimate with evidenced USD 2 changes net to 98 without creating confirmation.

Original acceptance context: Apply [P](../../PAYMENTS-ACCEPTANCE-158.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
