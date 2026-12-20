<!-- Invoicing tax treatment binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax treatment binding contract for Invoicing `discounts/evaluation`. The planned target `src/discounts/evaluation/tax_treatment_binding.rs` appears in the pinned master at source line 819.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Carry tax treatment binding with the exact named discounts / evaluation record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Invoicing tax treatment binding contract
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible tax treatment binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. Verify the tax treatment binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
