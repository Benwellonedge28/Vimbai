<!-- Src Grantmaking interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `applicant_reference.rs`, `application_review.rs`, `assessment_criteria.rs`, `award_commitment.rs`, `closeout.rs`, `disbursement_binding.rs`, `eligibility_policy.rs`, `funding_call.rs`, `grantee_monitoring.rs`, `grantmaking_programme.rs`, `performance_review.rs`, `selection_decision.rs`. The pinned owner design declares `src/grantmaking/mod.rs` at line 1023.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. Expose the mapped local interfaces: `applicant_reference.rs`, `application_review.rs`, `assessment_criteria.rs`, `award_commitment.rs`, `closeout.rs`, `disbursement_binding.rs`, `eligibility_policy.rs`, `funding_call.rs`, `grant_agreement.rs`, `grant_recovery_binding.rs`, `grantee_monitoring.rs`, `grantmaking_programme.rs`, `performance_review.rs`, `selection_decision.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `applicant_reference.rs`, `application_review.rs`, `assessment_criteria.rs`, `award_commitment.rs`, `closeout.rs`, `disbursement_binding.rs`, `eligibility_policy.rs`, `funding_call.rs`, `grantee_monitoring.rs`, `grantmaking_programme.rs`, `performance_review.rs`, `selection_decision.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved grant terms, fund policy and verified records
   ↓
Src Grantmaking interface composition
   ↓
grant stewardship and restricted budget reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible grantmaking module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PurposeMismatch`, `RestrictionReleaseUnverified`, `InsufficientEligibleBalance`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available. For this module, compare closure over `applicant_reference.rs`, `application_review.rs`, `assessment_criteria.rs`, `award_commitment.rs`, `closeout.rs`, `disbursement_binding.rs`, `eligibility_policy.rs`, `funding_call.rs`, `grantee_monitoring.rs`, `grantmaking_programme.rs`, `performance_review.rs`, `selection_decision.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
