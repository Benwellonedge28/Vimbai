# Ownership

This file owns the matching / methods module surface contract for Payments `matching/methods`. The planned target `src/matching/methods/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at pinned source line 1173.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `amount_match.rs`, `assisted_match_binding.rs`, `composite_match.rs`, `date_range_match.rs`, `exact_reference_match.rs`, `invoice_reference_match.rs`, `participant_match.rs`. Import is inert and cannot approve or move money.

Matching methods produce candidate evidence and distinguish a currency mismatch from a low-confidence match within one currency.

# Integration

```text
qualified external observations and accounting/receivables refs
   ↓
matching / methods module surface
   ↓
settlement and allocation evidence review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible matching / methods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare one USD 15 observation with USD 15 and ZWL 15 documents sharing a label. Only the USD document can be a candidate, and neither is applied automatically.

Original acceptance context: Apply [P](../../../PAYMENTS-ACCEPTANCE-158.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
