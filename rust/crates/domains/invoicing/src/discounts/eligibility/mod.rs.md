<!-- Src Discounts Eligibility composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src discounts eligibility module surface and declared child composition, including `customer_eligibility.rs`, `effective_period.rs`, `product_eligibility.rs`, `quantity_threshold.rs`, `service_eligibility.rs`, `usage_restrictions.rs`, `value_threshold.rs`. The pinned owner design declares `src/discounts/eligibility/mod.rs` at line 792.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Expose declared child interfaces: `customer_eligibility.rs`, `effective_period.rs`, `product_eligibility.rs`, `quantity_threshold.rs`, `service_eligibility.rs`, `usage_restrictions.rs`, `value_threshold.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `customer_eligibility.rs`, `effective_period.rs`, `product_eligibility.rs`, `quantity_threshold.rs`, `service_eligibility.rs`, `usage_restrictions.rs`, `value_threshold.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Src Discounts Eligibility composition boundary
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible discounts / eligibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. Exercise the composition with the verified neighboring interfaces `customer_eligibility.rs`, `effective_period.rs`, `product_eligibility.rs`, `quantity_threshold.rs`, `service_eligibility.rs`, `usage_restrictions.rs`, `value_threshold.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
