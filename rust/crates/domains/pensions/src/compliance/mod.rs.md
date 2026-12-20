<!-- Src Compliance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compliance_assessment_reference.rs`, `compliance_evidence.rs`, `compliance_profile.rs`, `exemptions.rs`, `funding_requirements.rs`, `investment_restrictions.rs`, `member_protection.rs`, `regulatory_authorisation.rs`, `regulatory_deadlines.rs`, `reporting_requirements.rs`, `scheme_registration.rs`, `transitional_rules.rs`. The pinned owner design declares `src/compliance/mod.rs` at line 1897.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Overlapping programmes require explicit coordination and conflict outcomes. No presumed eligibility, statutory rate or filing acceptance. Expose only mapped local interfaces: `benefit_requirements.rs`, `compliance_assessment_reference.rs`, `compliance_evidence.rs`, `compliance_profile.rs`, `contribution_requirements.rs`, `disclosure_requirements.rs`, `exemptions.rs`, `fiduciary_requirements.rs`, `funding_requirements.rs`, `investment_restrictions.rs`, `jurisdiction_requirements.rs`, `member_protection.rs`, `regulatory_authorisation.rs`, `regulatory_deadlines.rs`, `reporting_requirements.rs`, `scheme_registration.rs`, `transitional_rules.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `compliance_assessment_reference.rs`, `compliance_evidence.rs`, `compliance_profile.rs`, `exemptions.rs`, `funding_requirements.rs`, `investment_restrictions.rs`, `member_protection.rs`, `regulatory_authorisation.rs`, `regulatory_deadlines.rs`, `reporting_requirements.rs`, `scheme_registration.rs`, `transitional_rules.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scheme edition and authorized residency or service records
   ↓
Src Compliance interface composition
   ↓
benefit or compliance specialist review
~~~

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `AuthorityMissing`, `RuleNotEffective`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `programme_version`, `jurisdiction_ref`, `effective_interval`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two programmes both report a six-month interval; preserve each sourced interval and do not credit twelve months without authorized coordination. For this module, compare closure over `compliance_assessment_reference.rs`, `compliance_evidence.rs`, `compliance_profile.rs`, `exemptions.rs`, `funding_requirements.rs`, `investment_restrictions.rs`, `member_protection.rs`, `regulatory_authorisation.rs`, `regulatory_deadlines.rs`, `reporting_requirements.rs`, `scheme_registration.rs`, `transitional_rules.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
