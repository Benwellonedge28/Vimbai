<!-- Src Schemes Rules interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `benefits.rs`, `contributions.rs`, `eligibility.rs`, `evaluation.rs`, `exceptions.rs`, `indexation.rs`, `precedence.rs`, `retirement.rs`, `rule_set.rs`, `rule_version.rs`, `transfers.rs`, `vesting.rs`, `withdrawals.rs`. The pinned owner design declares `src/schemes/rules/mod.rs` at line 415.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. Expose only mapped local interfaces: `benefits.rs`, `contributions.rs`, `eligibility.rs`, `evaluation.rs`, `exceptions.rs`, `indexation.rs`, `precedence.rs`, `retirement.rs`, `rule_set.rs`, `rule_version.rs`, `transfers.rs`, `vesting.rs`, `withdrawals.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `benefits.rs`, `contributions.rs`, `eligibility.rs`, `evaluation.rs`, `exceptions.rs`, `indexation.rs`, `precedence.rs`, `retirement.rs`, `rule_set.rs`, `rule_version.rs`, `transfers.rs`, `vesting.rs`, `withdrawals.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scheme authority and validated employment history
   ↓
Src Schemes Rules interface composition
   ↓
member and entitlement records
~~~

# Scalability

No semantic limit is imposed on eligible schemes / rules module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ServiceConflict`, `BeneficiaryUnverified`, `RuleEditionUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration. For this module, compare closure over `benefits.rs`, `contributions.rs`, `eligibility.rs`, `evaluation.rs`, `exceptions.rs`, `indexation.rs`, `precedence.rs`, `retirement.rs`, `rule_set.rs`, `rule_version.rs`, `transfers.rs`, `vesting.rs`, `withdrawals.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
