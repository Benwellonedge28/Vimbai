<!-- Src Conversion interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accessibility.rs`, `book_context.rs`, `checkout_entry.rs`, `consent.rs`, `dismissal.rs`, `feature_discovery.rs`, `localisation.rs`, `plan_comparison.rs`, `recommendation.rs`, `upgrade_context.rs`. The pinned owner design declares `src/conversion/mod.rs` at line 1645.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. Expose the mapped local interfaces: `accessibility.rs`, `book_context.rs`, `checkout_entry.rs`, `consent.rs`, `dismissal.rs`, `feature_discovery.rs`, `localisation.rs`, `plan_comparison.rs`, `recommendation.rs`, `trial_offer.rs`, `upgrade_context.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `accessibility.rs`, `book_context.rs`, `checkout_entry.rs`, `consent.rs`, `dismissal.rs`, `feature_discovery.rs`, `localisation.rs`, `plan_comparison.rs`, `recommendation.rs`, `upgrade_context.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved offer edition and selected billing scope
   ↓
Src Conversion interface composition
   ↓
checkout preview and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible conversion module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quoted USD5 plan changes to USD6 before further purchases. Existing accepted USD5 remains documented; new checkout requires an updated confirmed offer. For this module, compare closure over `accessibility.rs`, `book_context.rs`, `checkout_entry.rs`, `consent.rs`, `dismissal.rs`, `feature_discovery.rs`, `localisation.rs`, `plan_comparison.rs`, `recommendation.rs`, `upgrade_context.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
