# Ownership

This file owns the matching / exceptions module surface contract for Payments `matching/exceptions`. The planned target `src/matching/exceptions/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at pinned source line 1183.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `ambiguous_payment.rs`, `amount_difference.rs`, `currency_difference.rs`, `duplicate_reference.rs`, `manual_resolution.rs`, `unmatched_payment.rs`. Import is inert and cannot approve or move money.

Exceptions must keep all plausible candidates and explicit review status without mutating either receipt or invoice.

# Integration

```text
qualified external observations and accounting/receivables refs
   ↓
matching / exceptions module surface
   ↓
settlement and allocation evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible matching / exceptions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Supply two open USD 75 invoices with the same reference and one payment row. Return both stable IDs as ambiguous; no invoice receives an allocation.

Original acceptance context: Apply [P](../../../PAYMENTS-ACCEPTANCE-158.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
