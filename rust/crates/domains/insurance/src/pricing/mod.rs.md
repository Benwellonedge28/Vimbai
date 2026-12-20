<!-- Src Pricing module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named pricing module interfaces, including `commission_loading.rs`, `contingency_loading.rs`, `discount.rs`, `expense_loading.rs`, `experience_rating.rs`, `exposure_basis.rs`, `no_claim_discount.rs`, `pricing_approval.rs`, `pricing_profile.rs`, `pricing_request.rs`, `pricing_result.rs`, `pricing_version.rs`, `profit_loading.rs`, `rating_factor.rs`, `rating_table_reference.rs`, `surcharge.rs`. The pinned owner design declares `src/pricing/mod.rs` at line 408.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A quote or premium assessment is not binding coverage or observed receipt; pin the incident-effective policy edition. Expose only mapped local interfaces: `actuarial_price_reference.rs`, `commission_loading.rs`, `contingency_loading.rs`, `discount.rs`, `expense_loading.rs`, `experience_rating.rs`, `exposure_basis.rs`, `no_claim_discount.rs`, `pricing_approval.rs`, `pricing_profile.rs`, `pricing_request.rs`, `pricing_result.rs`, `pricing_version.rs`, `profit_loading.rs`, `rating_factor.rs`, `rating_table_reference.rs`, `surcharge.rs`. Importing the module does not advance a business state. Expose each previously verified child interface only in its declared role: `commission_loading.rs`, `contingency_loading.rs`, `discount.rs`, `expense_loading.rs`, `experience_rating.rs`, `exposure_basis.rs`, `no_claim_discount.rs`, `pricing_approval.rs`, `pricing_profile.rs`, `pricing_request.rs`, `pricing_result.rs`, `pricing_version.rs`, `profit_loading.rs`, `rating_factor.rs`, `rating_table_reference.rs`, `surcharge.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved quote and bound policy terms
   ↓
Src Pricing module boundary
   ↓
coverage adjudicator and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible pricing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyNotBound`, `TermsConflict`, `UnknownLimit`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `coverage_window`, `quote_ref`, `limit_kind`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision. In a synthetic composition fixture, import each previously qualified child (`commission_loading.rs`, `contingency_loading.rs`, `discount.rs`, `expense_loading.rs`, `experience_rating.rs`, `exposure_basis.rs`, `no_claim_discount.rs`, `pricing_approval.rs`, `pricing_profile.rs`, `pricing_request.rs`, `pricing_result.rs`, `pricing_version.rs`, `profit_loading.rs`, `rating_factor.rs`, `rating_table_reference.rs`, `surcharge.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
