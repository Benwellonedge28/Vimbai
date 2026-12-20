<!-- Src Donations Acceptance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptance_decision.rs`, `donation_validation.rs`, `donor_condition_validation.rs`, `due_diligence_binding.rs`, `gift_acceptance_policy.rs`, `prohibited_gift_binding.rs`. The pinned owner design declares `src/donations/acceptance/mod.rs` at line 689.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. Expose the mapped local interfaces: `acceptance_decision.rs`, `donation_validation.rs`, `donor_condition_validation.rs`, `due_diligence_binding.rs`, `gift_acceptance_policy.rs`, `prohibited_gift_binding.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `acceptance_decision.rs`, `donation_validation.rs`, `donor_condition_validation.rs`, `due_diligence_binding.rs`, `gift_acceptance_policy.rs`, `prohibited_gift_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
donor intent and independently confirmed money or goods
   ↓
Src Donations Acceptance interface composition
   ↓
fund allocation, receipt review and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible donations / acceptance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `ValuationMissing`, `DonorBindingMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open. For this module, compare closure over `acceptance_decision.rs`, `donation_validation.rs`, `donor_condition_validation.rs`, `due_diligence_binding.rs`, `gift_acceptance_policy.rs`, `prohibited_gift_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
