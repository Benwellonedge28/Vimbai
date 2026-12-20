<!-- Src Groups Classifications module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classifications module interfaces, including `accumulating_savings_group.rs`, `community_savings_group.rs`, `custom_group.rs`, `family_savings_group.rs`, `mutual_assistance_group.rs`, `rotating_savings_group.rs`. The pinned owner design declares `src/groups/classifications/mod.rs` at line 1490.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Voting, schedule, pool contribution and actual payout remain separate. Only eligible, confirmed contributions affect available pool; no transfer execution by Partnerships. Expose the mapped local interfaces: `accumulating_savings_group.rs`, `community_savings_group.rs`, `custom_group.rs`, `family_savings_group.rs`, `mutual_assistance_group.rs`, `rotating_savings_group.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `accumulating_savings_group.rs`, `community_savings_group.rs`, `custom_group.rs`, `family_savings_group.rs`, `mutual_assistance_group.rs`, `rotating_savings_group.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved venture or group rules and participant facts
   ↓
Src Groups Classifications module boundary
   ↓
group-cycle projection and authorized reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible groups / classifications module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContributionUnverified`, `VoteScopeMismatch`, `PayoutUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pool_id`, `cycle_id`, `participant_scope`, `payout_revision`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three participants pledge USD20 each but only two contributions are verified. Pool shows USD40 confirmed and USD20 outstanding; proposed USD60 payout is blocked. In a synthetic composition fixture, import each previously qualified child (`accumulating_savings_group.rs`, `community_savings_group.rs`, `custom_group.rs`, `family_savings_group.rs`, `mutual_assistance_group.rs`, `rotating_savings_group.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
