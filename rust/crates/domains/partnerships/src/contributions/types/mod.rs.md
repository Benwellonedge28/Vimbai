<!-- Src Contributions Types interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `additional_contribution.rs`, `asset_contribution.rs`, `deferred_contribution.rs`, `intellectual_property.rs`, `monetary_contribution.rs`, `non_monetary_contribution.rs`, `service_contribution.rs`. The pinned owner design declares `src/contributions/types/mod.rs` at line 692.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Booked capital, a promise, a drawing and a repayable loan must have distinct kinds and reconciliation paths; retirement does not collapse their balances. Expose the mapped local interfaces: `additional_contribution.rs`, `asset_contribution.rs`, `deferred_contribution.rs`, `intellectual_property.rs`, `monetary_contribution.rs`, `non_monetary_contribution.rs`, `service_contribution.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `additional_contribution.rs`, `asset_contribution.rs`, `deferred_contribution.rs`, `intellectual_property.rs`, `monetary_contribution.rs`, `non_monetary_contribution.rs`, `service_contribution.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped partner commitment and verified contribution or drawing
   ↓
Src Contributions Types interface composition
   ↓
partner capital reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible contributions / types module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContributionUnverified`, `CapitalMethodMismatch`, `UnknownBalance`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `partner_id`, `capital_method`, `commitment_ref`, `actual_effect_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 committed and USD60 received remain USD100 committed, USD60 proven and USD40 outstanding; a separate USD20 partner loan does not increase capital. For this module, compare closure over `additional_contribution.rs`, `asset_contribution.rs`, `deferred_contribution.rs`, `intellectual_property.rs`, `monetary_contribution.rs`, `non_monetary_contribution.rs`, `service_contribution.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
