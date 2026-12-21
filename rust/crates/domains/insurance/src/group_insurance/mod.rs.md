<!-- Src Group Insurance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `dependent_coverage.rs`, `group_claim.rs`, `group_premium_allocation.rs`, `group_reference.rs`, `master_policy.rs`, `member_certificate.rs`, `member_eligibility.rs`, `member_enrollment.rs`, `membership_change.rs`. The pinned owner design declares `src/group_insurance/mod.rs` at line 717.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Allocate only to participating scopes under effective terms; assess gross claim separately from any recovery. Expose only mapped local interfaces: `dependent_coverage.rs`, `group_claim.rs`, `group_premium_allocation.rs`, `group_reference.rs`, `master_policy.rs`, `member_certificate.rs`, `member_eligibility.rs`, `member_enrollment.rs`, `membership_change.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `dependent_coverage.rs`, `group_claim.rs`, `group_premium_allocation.rs`, `group_reference.rs`, `master_policy.rs`, `member_certificate.rs`, `member_eligibility.rs`, `member_enrollment.rs`, `membership_change.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
participant scope and signed allocation terms
   ↓
Src Group Insurance interface composition
   ↓
coverage and recoverables views
~~~

# Scalability

No semantic limit is imposed on eligible group insurance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ParticipationUnproven`, `TreatyNotEffective`, `AllocationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `participation_ref`, `treaty_edition`, `counterparty_ref`, `applied_share`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve a USD100 gross claim with 30% ceded. Keep gross USD100; assessed recoverable USD30 does not become cash before a matched receipt. For this module, compare closure over `dependent_coverage.rs`, `group_claim.rs`, `group_premium_allocation.rs`, `group_reference.rs`, `master_policy.rs`, `member_certificate.rs`, `member_eligibility.rs`, `member_enrollment.rs`, `membership_change.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
