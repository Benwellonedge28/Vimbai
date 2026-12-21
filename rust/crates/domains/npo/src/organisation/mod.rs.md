<!-- Src Organisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `charitable_purpose.rs`, `legal_classification.rs`, `mission.rs`, `npo_profile.rs`, `organisation_reference.rs`, `public_benefit_status.rs`, `registration_binding.rs`, `vision.rs`. The pinned owner design declares `src/organisation/mod.rs` at line 434.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. Expose the mapped local interfaces: `charitable_purpose.rs`, `classification/`, `legal_classification.rs`, `lifecycle/`, `mission.rs`, `npo_profile.rs`, `organisation_reference.rs`, `public_benefit_status.rs`, `registration_binding.rs`, `structure/`, `vision.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `charitable_purpose.rs`, `legal_classification.rs`, `mission.rs`, `npo_profile.rs`, `organisation_reference.rs`, `public_benefit_status.rs`, `registration_binding.rs`, `vision.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized organisation charter, membership and tenant facts
   ↓
Src Organisation interface composition
   ↓
NPO registry and duty review
~~~

# Scalability

No semantic limit is imposed on eligible organisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `ApprovalStale`, `OrganisationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history. For this module, compare closure over `charitable_purpose.rs`, `legal_classification.rs`, `mission.rs`, `npo_profile.rs`, `organisation_reference.rs`, `public_benefit_status.rs`, `registration_binding.rs`, `vision.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
