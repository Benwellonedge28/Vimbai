# Ownership

This file owns the donated equipment contract for Npo `in_kind`. The planned target `src/in_kind/donated_equipment.rs` appears in the [pinned master](../../NPO-DESIGN.md) at source line 734.

Exact planned placement: [pinned master](../../NPO-DESIGN.md) at source line 734; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. For donated equipment, pin the in kind record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

Reconciliation rule: An in-kind donation register records a donated office desk item reference, observed receipt and any separately supplied valuation evidence independently.

# Integration

```text
donor intent and independently confirmed money or goods
   ↓
donated equipment
   ↓
fund allocation, receipt review and Accounting intake
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible donated equipment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `ValuationMissing`, `DonorBindingMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fictional community club receives donation descriptor D1 for one desk with no receipt or valuation evidence; read intended item D1 and leave receipt and valuation unknown.

Apply [N03](../../NPO-ACCEPTANCE-165.md#n03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
