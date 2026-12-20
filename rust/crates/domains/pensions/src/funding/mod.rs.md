<!-- Src Funding interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `funding_arrangement.rs`, `funding_deficit.rs`, `funding_policy.rs`, `funding_position.rs`, `funding_ratio.rs`, `funding_requirement.rs`, `funding_schedule.rs`, `funding_surplus.rs`, `funding_target.rs`. The pinned owner design declares `src/funding/mod.rs` at line 1054.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep verified zero separate from expected or missing returns. Estimates never substitute for confirmed assets or funding. Expose only mapped local interfaces: `assessment/`, `funding_arrangement.rs`, `funding_deficit.rs`, `funding_policy.rs`, `funding_position.rs`, `funding_ratio.rs`, `funding_requirement.rs`, `funding_schedule.rs`, `funding_surplus.rs`, `funding_target.rs`, `models/`, `recovery/`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `funding_arrangement.rs`, `funding_deficit.rs`, `funding_policy.rs`, `funding_position.rs`, `funding_ratio.rs`, `funding_requirement.rs`, `funding_schedule.rs`, `funding_surplus.rs`, `funding_target.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified custodian statement and actuarial inputs
   ↓
Src Funding interface composition
   ↓
funding and fiduciary review
~~~

# Scalability

No semantic limit is imposed on eligible funding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActualReturnUnknown`, `ValuationCutoffMismatch`, `UnverifiedHolding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `valuation_cutoff`, `assumption_edition`, `return_source`, `exact_money`, `asset_owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero. For this module, compare closure over `funding_arrangement.rs`, `funding_deficit.rs`, `funding_policy.rs`, `funding_position.rs`, `funding_ratio.rs`, `funding_requirement.rs`, `funding_schedule.rs`, `funding_surplus.rs`, `funding_target.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
