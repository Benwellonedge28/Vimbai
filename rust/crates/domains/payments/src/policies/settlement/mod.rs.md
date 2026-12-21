# Ownership

This file owns the policies / settlement module surface contract for Payments `policies/settlement`. The planned target `src/policies/settlement/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 2221.

Exact planned location: [pinned master](../../../PAYMENTS-DESIGN.md) line 2221; design only, not implementation or execution evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `fee_classification.rs`, `settlement_requirement.rs`, `settlement_tolerance.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Settlement-policy descriptors and actual independently received settlement observations remain unrelated until exact reference evidence exists. Exact direct child contracts: `fee_classification.rs`, `settlement_requirement.rs`, `settlement_tolerance.rs`.

# Integration

```text
qualified external observations and accounting/receivables refs
   ↓
policies / settlement module surface
   ↓
settlement and allocation evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible policies / settlement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Policy revision P2 present, receipt references P1; retain P1 and P2 independently, do not infer settlement for P2.

Apply [P](../../../PAYMENTS-ACCEPTANCE-158.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
