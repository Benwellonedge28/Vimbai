<!-- Src Taxation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `exclusive_price_binding.rs`, `exemption_binding.rs`, `inclusive_price_binding.rs`, `invoice_tax_binding.rs`, `line_tax_binding.rs`, `reverse_charge_binding.rs`, `tax_adjustment_binding.rs`, `tax_context.rs`, `tax_evidence_validation.rs`, `tax_rounding_binding.rs`, `tax_snapshot.rs`. The pinned owner design declares `src/taxation/mod.rs` at line 1365.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Expose declared child interfaces: `exclusive_price_binding.rs`, `exemption_binding.rs`, `inclusive_price_binding.rs`, `invoice_tax_binding.rs`, `line_tax_binding.rs`, `reverse_charge_binding.rs`, `tax_adjustment_binding.rs`, `tax_context.rs`, `tax_evidence_validation.rs`, `tax_request.rs`, `tax_result_binding.rs`, `tax_rounding_binding.rs`, `tax_snapshot.rs`, `withholding_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `exclusive_price_binding.rs`, `exemption_binding.rs`, `inclusive_price_binding.rs`, `invoice_tax_binding.rs`, `line_tax_binding.rs`, `reverse_charge_binding.rs`, `tax_adjustment_binding.rs`, `tax_context.rs`, `tax_evidence_validation.rs`, `tax_rounding_binding.rs`, `tax_snapshot.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Src Taxation interface composition
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible taxation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. For this module, compare closure over `exclusive_price_binding.rs`, `exemption_binding.rs`, `inclusive_price_binding.rs`, `invoice_tax_binding.rs`, `line_tax_binding.rs`, `reverse_charge_binding.rs`, `tax_adjustment_binding.rs`, `tax_context.rs`, `tax_evidence_validation.rs`, `tax_rounding_binding.rs`, `tax_snapshot.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
