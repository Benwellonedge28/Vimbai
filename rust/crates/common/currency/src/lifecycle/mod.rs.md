# lifecycle/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activation.rs`, `announcement.rs`, `circulation.rs`, `demonetisation.rs`, `history.rs`, `introduction.rs`, `redemption_period.rs`, `reintroduction.rs`, `replacement.rs`, `status.rs`, `suspension.rs`, `transition.rs`, `withdrawal.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 382.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Currency changeover needs an approved ratio, date and scope. Keep original exact amounts in their original currency; a display name change is not a conversion. Expose only the applicable mapped interfaces: `activation.rs`, `announcement.rs`, `circulation.rs`, `demonetisation.rs`, `history.rs`, `introduction.rs`, `redemption_period.rs`, `reintroduction.rs`, `replacement.rs`, `status.rs`, `suspension.rs`, `transition.rs`, `withdrawal.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `activation.rs`, `announcement.rs`, `circulation.rs`, `demonetisation.rs`, `history.rs`, `introduction.rs`, `redemption_period.rs`, `reintroduction.rs`, `replacement.rs`, `status.rs`, `suspension.rs`, `transition.rs`, `withdrawal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned currency records and independently sourced changeover policy
   ↓
Src Lifecycle interface composition
   ↓
migration and historical reporting
~~~

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RatioMissing`, `CutoffMismatch`, `ChangeoverUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `target_id`, `ratio_ref`, `effective_at`, `mapping_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio. For this module, compare closure over `activation.rs`, `announcement.rs`, `circulation.rs`, `demonetisation.rs`, `history.rs`, `introduction.rs`, `redemption_period.rs`, `reintroduction.rs`, `replacement.rs`, `status.rs`, `suspension.rs`, `transition.rs`, `withdrawal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
