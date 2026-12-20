<!-- Src Retirement interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `deferred_retirement.rs`, `history.rs`, `phased_retirement.rs`, `retirement_application.rs`, `retirement_assessment.rs`, `retirement_award.rs`, `retirement_cancellation.rs`, `retirement_date.rs`, `retirement_election.rs`, `retirement_eligibility.rs`, `retirement_income_plan.rs`, `retirement_options.rs`, `retirement_revision.rs`, `retirement_transition.rs`, `return_to_employment.rs`. The pinned owner design declares `src/retirement/mod.rs` at line 930.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A projection or eligibility decision cannot disburse; transfer-out and destination acceptance are distinct and tied to the same scoped operation. Expose only mapped local interfaces: `deferred_retirement.rs`, `history.rs`, `phased_retirement.rs`, `retirement_application.rs`, `retirement_assessment.rs`, `retirement_award.rs`, `retirement_cancellation.rs`, `retirement_date.rs`, `retirement_election.rs`, `retirement_eligibility.rs`, `retirement_income_plan.rs`, `retirement_options.rs`, `retirement_revision.rs`, `retirement_transition.rs`, `return_to_employment.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `deferred_retirement.rs`, `history.rs`, `phased_retirement.rs`, `retirement_application.rs`, `retirement_assessment.rs`, `retirement_award.rs`, `retirement_cancellation.rs`, `retirement_date.rs`, `retirement_election.rs`, `retirement_eligibility.rs`, `retirement_income_plan.rs`, `retirement_options.rs`, `retirement_revision.rs`, `retirement_transition.rs`, `return_to_employment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved rule edition and member evidence
   ↓
Src Retirement interface composition
   ↓
benefit review and authorized settlement observer
~~~

# Scalability

No semantic limit is imposed on eligible retirement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EntitlementUnqualified`, `TransferUnconfirmed`, `DecisionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `entitlement_revision`, `decision_ref`, `member_ref`, `benefit_form`, `transfer_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A transfer of USD500 is approved and the receiving scheme acknowledges a request only; neither final acceptance nor settlement may be recorded. For this module, compare closure over `deferred_retirement.rs`, `history.rs`, `phased_retirement.rs`, `retirement_application.rs`, `retirement_assessment.rs`, `retirement_award.rs`, `retirement_cancellation.rs`, `retirement_date.rs`, `retirement_election.rs`, `retirement_eligibility.rs`, `retirement_income_plan.rs`, `retirement_options.rs`, `retirement_revision.rs`, `retirement_transition.rs`, `return_to_employment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
