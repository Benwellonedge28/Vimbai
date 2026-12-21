# Ownership

This file owns the allocation module surface contract for Payments `allocation`. The planned target `src/allocation/mod.rs` appears in the [pinned master](../../PAYMENTS-DESIGN.md) at pinned source line 1196.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `allocation_capacity_guard.rs`, `allocation_receipt.rs`, `allocation_reconciliation.rs`, `allocation_reference.rs`, `allocation_request.rs`, `capital_allocation_binding.rs`, `invoice_allocation_binding.rs`, `partial_application.rs`, `payable_allocation_binding.rs`, `payment_availability.rs`, `payroll_allocation_binding.rs`, `receivable_allocation_binding.rs`, `tax_allocation_binding.rs`, `unapplied_payment.rs`. Import is inert and cannot approve or move money.

Independent confirmation of receipt and an allocation applied by the invoice owner are different records; allocations preserve invoice and receipt references.

# Integration

```text
qualified external observations and accounting/receivables refs
   ↓
allocation module surface
   ↓
settlement and allocation evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible allocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply a verified USD 30 receipt for an invoice of USD 100. Before application its balance remains 100; one accepted allocation reduces it to 70, even if delivered twice.

Original acceptance context: Apply [P](../../PAYMENTS-ACCEPTANCE-158.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
