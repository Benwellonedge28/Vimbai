<!-- Src Life interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annuity_contract.rs`, `cash_value_reference.rs`, `endowment.rs`, `funeral_insurance.rs`, `life_policy_lifecycle.rs`, `participating_policy.rs`, `policy_loan_reference.rs`, `policyholder_bonus.rs`, `surrender_value_reference.rs`, `term_life.rs`, `universal_life.rs`, `whole_life.rs`. The pinned owner design declares `src/life/mod.rs` at line 579.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. Expose only mapped local interfaces: `annuity_contract.rs`, `cash_value_reference.rs`, `endowment.rs`, `funeral_insurance.rs`, `investment_linked_policy.rs`, `life_policy_lifecycle.rs`, `participating_policy.rs`, `policy_loan_reference.rs`, `policyholder_bonus.rs`, `surrender_value_reference.rs`, `term_life.rs`, `universal_life.rs`, `whole_life.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `annuity_contract.rs`, `cash_value_reference.rs`, `endowment.rs`, `funeral_insurance.rs`, `life_policy_lifecycle.rs`, `participating_policy.rs`, `policy_loan_reference.rs`, `policyholder_bonus.rs`, `surrender_value_reference.rs`, `term_life.rs`, `universal_life.rs`, `whole_life.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
bound product edition and authorized event evidence
   ↓
Src Life interface composition
   ↓
product-specific adjudication
~~~

# Scalability

No semantic limit is imposed on eligible life module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EventOutOfScope`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two conflicting observations straddle the bound parametric threshold. Preserve both and create no payable until the designated evidence owner resolves them. For this module, compare closure over `annuity_contract.rs`, `cash_value_reference.rs`, `endowment.rs`, `funeral_insurance.rs`, `life_policy_lifecycle.rs`, `participating_policy.rs`, `policy_loan_reference.rs`, `policyholder_bonus.rs`, `surrender_value_reference.rs`, `term_life.rs`, `universal_life.rs`, `whole_life.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
