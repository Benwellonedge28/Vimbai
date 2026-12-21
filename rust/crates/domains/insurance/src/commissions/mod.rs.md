<!-- Src Commissions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `commission_adjustment.rs`, `commission_agreement_reference.rs`, `commission_clawback.rs`, `commission_entitlement.rs`, `commission_payable_reference.rs`, `commission_reconciliation.rs`, `commission_schedule.rs`, `initial_commission.rs`, `renewal_commission.rs`. The pinned owner design declares `src/commissions/mod.rs` at line 850.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A quote or premium assessment is not binding coverage or observed receipt; pin the incident-effective policy edition. Expose only mapped local interfaces: `commission_adjustment.rs`, `commission_agreement_reference.rs`, `commission_clawback.rs`, `commission_entitlement.rs`, `commission_payable_reference.rs`, `commission_reconciliation.rs`, `commission_schedule.rs`, `initial_commission.rs`, `renewal_commission.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `commission_adjustment.rs`, `commission_agreement_reference.rs`, `commission_clawback.rs`, `commission_entitlement.rs`, `commission_payable_reference.rs`, `commission_reconciliation.rs`, `commission_schedule.rs`, `initial_commission.rs`, `renewal_commission.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved quote and bound policy terms
   ↓
Src Commissions interface composition
   ↓
coverage adjudicator and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible commissions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PolicyNotBound`, `TermsConflict`, `UnknownLimit`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `coverage_window`, `quote_ref`, `limit_kind`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision. For this module, compare closure over `commission_adjustment.rs`, `commission_agreement_reference.rs`, `commission_clawback.rs`, `commission_entitlement.rs`, `commission_payable_reference.rs`, `commission_reconciliation.rs`, `commission_schedule.rs`, `initial_commission.rs`, `renewal_commission.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
