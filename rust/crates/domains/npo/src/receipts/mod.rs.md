<!-- Src Receipts module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named receipts module interfaces, including `authenticity_evidence.rs`, `delivery_binding.rs`, `document_rendering_binding.rs`, `donation_receipt.rs`, `donor_acknowledgement.rs`, `receipt_cancellation.rs`, `receipt_correction.rs`, `receipt_eligibility.rs`, `receipt_issuance.rs`, `receipt_number_binding.rs`, `receipt_reference.rs`, `receipt_verification_binding.rs`. The pinned owner design declares `src/receipts/mod.rs` at line 1608.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. Expose the mapped local interfaces: `authenticity_evidence.rs`, `delivery_binding.rs`, `document_rendering_binding.rs`, `donation_receipt.rs`, `donor_acknowledgement.rs`, `receipt_cancellation.rs`, `receipt_correction.rs`, `receipt_eligibility.rs`, `receipt_issuance.rs`, `receipt_number_binding.rs`, `receipt_reference.rs`, `receipt_verification_binding.rs`, `tax_deductibility_binding.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `authenticity_evidence.rs`, `delivery_binding.rs`, `document_rendering_binding.rs`, `donation_receipt.rs`, `donor_acknowledgement.rs`, `receipt_cancellation.rs`, `receipt_correction.rs`, `receipt_eligibility.rs`, `receipt_issuance.rs`, `receipt_number_binding.rs`, `receipt_reference.rs`, `receipt_verification_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
donor intent and independently confirmed money or goods
   ↓
Src Receipts module boundary
   ↓
fund allocation, receipt review and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible receipts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `ValuationMissing`, `DonorBindingMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open. In a synthetic composition fixture, import each previously qualified child (`authenticity_evidence.rs`, `delivery_binding.rs`, `document_rendering_binding.rs`, `donation_receipt.rs`, `donor_acknowledgement.rs`, `receipt_cancellation.rs`, `receipt_correction.rs`, `receipt_eligibility.rs`, `receipt_issuance.rs`, `receipt_number_binding.rs`, `receipt_reference.rs`, `receipt_verification_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
