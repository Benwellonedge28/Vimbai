<!-- Src Eligibility composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src eligibility module surface and declared child composition, including `age_requirement.rs`, `contribution_requirement.rs`, `decision.rs`, `dependant_requirement.rs`, `eligibility_rule.rs`, `employment_requirement.rs`, `evaluation.rs`, `exceptions.rs`, `income_requirement.rs`, `membership_requirement.rs`, `qualifying_period.rs`, `residency_requirement.rs`, `service_requirement.rs`, `waiting_period.rs`. The pinned owner design declares `src/eligibility/mod.rs` at line 573.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. Expose only mapped local interfaces: `age_requirement.rs`, `contribution_requirement.rs`, `decision.rs`, `dependant_requirement.rs`, `disability_requirement.rs`, `eligibility_rule.rs`, `employment_requirement.rs`, `evaluation.rs`, `evidence.rs`, `exceptions.rs`, `income_requirement.rs`, `membership_requirement.rs`, `qualifying_period.rs`, `residency_requirement.rs`, `service_requirement.rs`, `waiting_period.rs`. Importing the module does not advance a business state. Keep the previously verified interfaces `age_requirement.rs`, `contribution_requirement.rs`, `decision.rs`, `dependant_requirement.rs`, `eligibility_rule.rs`, `employment_requirement.rs`, `evaluation.rs`, `exceptions.rs`, `income_requirement.rs`, `membership_requirement.rs`, `qualifying_period.rs`, `residency_requirement.rs`, `service_requirement.rs`, `waiting_period.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scheme authority and validated employment history
   ↓
Src Eligibility composition boundary
   ↓
member and entitlement records
~~~

# Scalability

No semantic limit is imposed on eligible eligibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ServiceConflict`, `BeneficiaryUnverified`, `RuleEditionUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration. Exercise the composition with the verified neighboring interfaces `age_requirement.rs`, `contribution_requirement.rs`, `decision.rs`, `dependant_requirement.rs`, `eligibility_rule.rs`, `employment_requirement.rs`, `evaluation.rs`, `exceptions.rs`, `income_requirement.rs`, `membership_requirement.rs`, `qualifying_period.rs`, `residency_requirement.rs`, `service_requirement.rs`, `waiting_period.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
