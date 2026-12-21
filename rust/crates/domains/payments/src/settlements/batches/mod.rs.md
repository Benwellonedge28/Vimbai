# Ownership

This file owns the settlements / batches module surface contract for Payments `settlements/batches`. The planned target `src/settlements/batches/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at pinned source line 1233.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `batch_adjustment_binding.rs`, `batch_fee_binding.rs`, `batch_gross_amount.rs`, `batch_net_amount.rs`, `batch_reconciliation.rs`, `batch_transaction_binding.rs`, `settlement_batch.rs`. Import is inert and cannot approve or move money.

A provider settlement batch may include supported and unresolved lines; the latter cannot be counted as confirmed merely because the batch header is marked complete.

# Integration

```text
qualified external observations and accounting/receivables refs
   ↓
settlements / batches module surface
   ↓
settlement and allocation evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible settlements / batches module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Load USD 97 net with independent proof for USD 60 only. Show 60 confirmed and 37 open with matching original row identities and no invoice adjustments.

Original acceptance context: Apply [P](../../../PAYMENTS-ACCEPTANCE-158.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
