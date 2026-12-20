<!-- Src Membership interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `association_member_reference.rs`, `membership_application.rs`, `membership_category.rs`, `membership_dues_binding.rs`, `membership_eligibility.rs`, `membership_period.rs`, `membership_renewal.rs`, `membership_status.rs`, `membership_suspension.rs`, `membership_termination.rs`, `participation_rights.rs`, `voting_eligibility.rs`. The pinned owner design declares `src/membership/mod.rs` at line 1326.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Organisation status and membership do not grant platform permissions or prove jurisdictional status. Require separate delegation and effective version. Expose the mapped local interfaces: `association_member_reference.rs`, `membership_application.rs`, `membership_category.rs`, `membership_dues_binding.rs`, `membership_eligibility.rs`, `membership_period.rs`, `membership_renewal.rs`, `membership_status.rs`, `membership_suspension.rs`, `membership_termination.rs`, `participation_rights.rs`, `voting_eligibility.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `association_member_reference.rs`, `membership_application.rs`, `membership_category.rs`, `membership_dues_binding.rs`, `membership_eligibility.rs`, `membership_period.rs`, `membership_renewal.rs`, `membership_status.rs`, `membership_suspension.rs`, `membership_termination.rs`, `participation_rights.rs`, `voting_eligibility.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized organisation charter, membership and tenant facts
   ↓
Src Membership interface composition
   ↓
NPO registry and duty review
~~~

# Scalability

No semantic limit is imposed on eligible membership module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeConflict`, `ApprovalStale`, `OrganisationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `organisation_id`, `charter_edition`, `committee_scope`, `approval_ref`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history. For this module, compare closure over `association_member_reference.rs`, `membership_application.rs`, `membership_category.rs`, `membership_dues_binding.rs`, `membership_eligibility.rs`, `membership_period.rs`, `membership_renewal.rs`, `membership_status.rs`, `membership_suspension.rs`, `membership_termination.rs`, `participation_rights.rs`, `voting_eligibility.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
