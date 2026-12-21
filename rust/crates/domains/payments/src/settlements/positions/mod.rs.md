# Ownership

This file owns the settlements / positions module surface contract for Payments `settlements/positions`. The planned target `src/settlements/positions/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at pinned source line 1243.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `completed_settlement.rs`, `delayed_settlement.rs`, `failed_settlement.rs`, `partial_settlement.rs`, `pending_settlement.rs`, `returned_settlement.rs`, `withheld_settlement.rs`. Import is inert and cannot approve or move money.

Position reporting separates confirmed and projected amounts by currency and cutoff rather than forcing one mixed-currency total.

# Integration

```text
qualified external observations and accounting/receivables refs
   ↓
settlements / positions module surface
   ↓
settlement and allocation evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible settlements / positions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Record confirmed USD 97 and projected EUR 97 in a single cutoff. Return distinct currency/status cells, neither a scalar 194 nor an assertion both settled.

Original acceptance context: Apply [P](../../../PAYMENTS-ACCEPTANCE-158.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
