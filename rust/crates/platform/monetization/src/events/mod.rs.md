<!-- Src Events interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `preferences.rs`, `schema_version.rs`, `trial_expiry.rs`, `usage_threshold.rs`. The pinned owner design declares `src/events/mod.rs` at line 1910.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. Expose the mapped local interfaces: `cancellation.rs`, `commercial_events/`, `consumer.rs`, `dead_letter.rs`, `delivery.rs`, `downgrade.rs`, `envelope.rs`, `ordering.rs`, `payment_failure.rs`, `preferences.rs`, `price_change.rs`, `publisher.rs`, `renewal.rs`, `replay.rs`, `schema_version.rs`, `trial_expiry.rs`, `usage_threshold.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `preferences.rs`, `schema_version.rs`, `trial_expiry.rs`, `usage_threshold.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Src Events interface composition
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Payment confirmed for Book A cannot grant paid service to Book B. A support viewer may see a scoped diagnostic but cannot change the state or export private payment data. For this module, compare closure over `preferences.rs`, `schema_version.rs`, `trial_expiry.rs`, `usage_threshold.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
