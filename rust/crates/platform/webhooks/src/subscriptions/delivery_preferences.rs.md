<!-- Delivery Preferences scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the delivery preferences contract for Webhooks `subscriptions`. The pinned owner design declares `src/subscriptions/delivery_preferences.rs` at line 553.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For delivery preferences, record transport, receiver processing and owner effect separately, using the same scoped original operation. No independent effect can be inferred from status labels.

# Integration

~~~text
approved destination catalogue and current tenant subscriptions
   ↓
Delivery Preferences scoped contract
   ↓
webhook admission
~~~

# Scalability

No semantic limit is imposed on eligible delivery preferences work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A destination approved for Book A is not eligible for Book B even if event names match; no business data is sent. File-specific observation to verify: For delivery preferences, record transport, receiver processing and owner effect separately, using the same scoped original operation. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
