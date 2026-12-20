<!-- Tax Deductibility Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax deductibility binding contract for Npo `receipts`. The pinned owner design declares `src/receipts/tax_deductibility_binding.rs` at line 1614.

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. For tax deductibility binding, pin the receipts record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

# Integration

~~~text
donor intent and independently confirmed money or goods
   ↓
Tax Deductibility Binding evidence boundary
   ↓
fund allocation, receipt review and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible tax deductibility binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `ValuationMissing`, `DonorBindingMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open. At the tax deductibility binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For tax deductibility binding, pin the receipts record, scope and business-effective interval. Compare source result, not an inferred write.
