<!-- Src Compliance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accessibility.rs`, `availability.rs`, `consumer_rights.rs`, `data_residency.rs`, `evidence.rs`, `jurisdiction.rs`, `minors.rs`, `platform_rules.rs`, `policy_registry.rs`, `taxation.rs`. The pinned owner design declares `src/compliance/mod.rs` at line 1930.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. Expose the mapped local interfaces: `accessibility.rs`, `availability.rs`, `cancellation_rules.rs`, `consumer_rights.rs`, `data_residency.rs`, `evidence.rs`, `jurisdiction.rs`, `minors.rs`, `platform_rules.rs`, `policy_registry.rs`, `privacy.rs`, `subscription_rules.rs`, `taxation.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `accessibility.rs`, `availability.rs`, `consumer_rights.rs`, `data_residency.rs`, `evidence.rs`, `jurisdiction.rs`, `minors.rs`, `platform_rules.rs`, `policy_registry.rs`, `taxation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Src Compliance interface composition
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Payment confirmed for Book A cannot grant paid service to Book B. A support viewer may see a scoped diagnostic but cannot change the state or export private payment data. For this module, compare closure over `accessibility.rs`, `availability.rs`, `consumer_rights.rs`, `data_residency.rs`, `evidence.rs`, `jurisdiction.rs`, `minors.rs`, `platform_rules.rs`, `policy_registry.rs`, `taxation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
