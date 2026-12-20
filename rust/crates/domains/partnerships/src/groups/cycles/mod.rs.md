<!-- Src Groups Cycles interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cycle_completion.rs`, `cycle_definition.rs`, `cycle_history.rs`, `cycle_opening.rs`, `cycle_progress.rs`, `cycle_reconciliation.rs`, `cycle_reference.rs`. The pinned owner design declares `src/groups/cycles/mod.rs` at line 1519.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Voting, schedule, pool contribution and actual payout remain separate. Only eligible, confirmed contributions affect available pool; no transfer execution by Partnerships. Expose the mapped local interfaces: `cycle_completion.rs`, `cycle_definition.rs`, `cycle_history.rs`, `cycle_opening.rs`, `cycle_progress.rs`, `cycle_reconciliation.rs`, `cycle_reference.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `cycle_completion.rs`, `cycle_definition.rs`, `cycle_history.rs`, `cycle_opening.rs`, `cycle_progress.rs`, `cycle_reconciliation.rs`, `cycle_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved venture or group rules and participant facts
   ↓
Src Groups Cycles interface composition
   ↓
group-cycle projection and authorized reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible groups / cycles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContributionUnverified`, `VoteScopeMismatch`, `PayoutUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pool_id`, `cycle_id`, `participant_scope`, `payout_revision`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three participants pledge USD20 each but only two contributions are verified. Pool shows USD40 confirmed and USD20 outstanding; proposed USD60 payout is blocked. For this module, compare closure over `cycle_completion.rs`, `cycle_definition.rs`, `cycle_history.rs`, `cycle_opening.rs`, `cycle_progress.rs`, `cycle_reconciliation.rs`, `cycle_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
