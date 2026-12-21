<!-- Src Discounts Evaluation composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `discount_calculation.rs`, `discount_explanation.rs`, `discount_quote.rs`, `historical_snapshot.rs`, `rounding_binding.rs`, `rule_evaluation.rs`, `tax_treatment_binding.rs`. The pinned owner design declares `src/discounts/evaluation/mod.rs` at line 814.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Expose declared child interfaces: `discount_calculation.rs`, `discount_explanation.rs`, `discount_quote.rs`, `historical_snapshot.rs`, `rounding_binding.rs`, `rule_evaluation.rs`, `tax_treatment_binding.rs`. Import is inert and cannot approve or move money. Preserve child authority for `discount_calculation.rs`, `discount_explanation.rs`, `discount_quote.rs`, `historical_snapshot.rs`, `rounding_binding.rs`, `rule_evaluation.rs`, `tax_treatment_binding.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Src Discounts Evaluation composition contract
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible discounts / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. Independently exercise the boundary with `discount_calculation.rs`, `discount_explanation.rs`, `discount_quote.rs`, `historical_snapshot.rs`, `rounding_binding.rs`, `rule_evaluation.rs`, `tax_treatment_binding.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
