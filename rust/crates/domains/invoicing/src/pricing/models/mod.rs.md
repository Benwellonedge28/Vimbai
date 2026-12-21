<!-- Src Pricing Models module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named models module interfaces, including `custom_pricing.rs`, `fixed_price.rs`, `graduated_price.rs`, `minimum_charge.rs`, `negotiated_price.rs`, `package_price.rs`, `tiered_price.rs`, `unit_price.rs`, `volume_price.rs`. The pinned owner design declares `src/pricing/models/mod.rs` at line 734.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Expose declared child interfaces: `custom_pricing.rs`, `fixed_price.rs`, `graduated_price.rs`, `minimum_charge.rs`, `negotiated_price.rs`, `package_price.rs`, `tiered_price.rs`, `unit_price.rs`, `volume_price.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `custom_pricing.rs`, `fixed_price.rs`, `graduated_price.rs`, `minimum_charge.rs`, `negotiated_price.rs`, `package_price.rs`, `tiered_price.rs`, `unit_price.rs`, `volume_price.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Src Pricing Models module boundary
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible pricing / models module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. In a synthetic composition fixture, import each previously qualified child (`custom_pricing.rs`, `fixed_price.rs`, `graduated_price.rs`, `minimum_charge.rs`, `negotiated_price.rs`, `package_price.rs`, `tiered_price.rs`, `unit_price.rs`, `volume_price.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
