<!-- Src Accounting Facts interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_contribution_fact.rs`, `capital_withdrawal_fact.rs`, `dissolution_distribution_fact.rs`, `estate_entitlement_fact.rs`, `goodwill_entitlement_fact.rs`, `group_contribution_fact.rs`, `interest_on_capital_fact.rs`, `interest_on_drawings_fact.rs`, `loss_appropriation_fact.rs`, `partner_admission_fact.rs`, `partner_drawing_fact.rs`, `partner_remuneration_fact.rs`, `partner_retirement_fact.rs`, `profit_appropriation_fact.rs`, `realisation_fact.rs`. The pinned owner design declares `src/accounting/facts/mod.rs` at line 1739.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Allocation uses closed period scope, approved ratios and explicit residual beneficiary or review policy. Do not overwrite a read source or infer statutory treatment. Expose the mapped local interfaces: `capital_contribution_fact.rs`, `capital_withdrawal_fact.rs`, `dissolution_distribution_fact.rs`, `estate_entitlement_fact.rs`, `goodwill_entitlement_fact.rs`, `group_contribution_fact.rs`, `group_payout_fact.rs`, `interest_on_capital_fact.rs`, `interest_on_drawings_fact.rs`, `loss_appropriation_fact.rs`, `partner_admission_fact.rs`, `partner_drawing_fact.rs`, `partner_remuneration_fact.rs`, `partner_retirement_fact.rs`, `profit_appropriation_fact.rs`, `realisation_fact.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `capital_contribution_fact.rs`, `capital_withdrawal_fact.rs`, `dissolution_distribution_fact.rs`, `estate_entitlement_fact.rs`, `goodwill_entitlement_fact.rs`, `group_contribution_fact.rs`, `interest_on_capital_fact.rs`, `interest_on_drawings_fact.rs`, `loss_appropriation_fact.rs`, `partner_admission_fact.rs`, `partner_drawing_fact.rs`, `partner_remuneration_fact.rs`, `partner_retirement_fact.rs`, `profit_appropriation_fact.rs`, `realisation_fact.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved prior-period figures and ratio edition
   ↓
Src Accounting Facts interface composition
   ↓
Accounting recognition and partner statements
~~~

# Scalability

No semantic limit is imposed on eligible accounting / facts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisNotApproved`, `AllocationOutOfBalance`, `JurisdictionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `period_ref`, `allocation_edition`, `input_receipt_refs`, `residual_rule`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD100.01 at equal approved ratios using recorded cent-residual rule: totals equal USD100.01; changing the partner sort order cannot change recipient of the cent. For this module, compare closure over `capital_contribution_fact.rs`, `capital_withdrawal_fact.rs`, `dissolution_distribution_fact.rs`, `estate_entitlement_fact.rs`, `goodwill_entitlement_fact.rs`, `group_contribution_fact.rs`, `interest_on_capital_fact.rs`, `interest_on_drawings_fact.rs`, `loss_appropriation_fact.rs`, `partner_admission_fact.rs`, `partner_drawing_fact.rs`, `partner_remuneration_fact.rs`, `partner_retirement_fact.rs`, `profit_appropriation_fact.rs`, `realisation_fact.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
