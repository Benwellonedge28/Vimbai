<!-- Webhooks consumption checkpoint binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the consumption checkpoint binding contract for Webhooks `integration/events`. The planned target `src/integration/events/consumption_checkpoint_binding.rs` appears in the pinned master at source line 1753.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For consumption checkpoint binding, resolve the original scoped identity and durable checkpoint. Preserve unresolved outcomes; never infer failure or success after a lost reply.

# Integration

~~~text
approved destination catalogue and current tenant subscriptions
   ↓
Webhooks consumption checkpoint binding
   ↓
webhook admission
~~~

# Scalability

No semantic limit is imposed on eligible consumption checkpoint binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A destination approved for Book A is not eligible for Book B even if event names match; no business data is sent. Separately verify this consumption checkpoint binding read model reports unavailable rather than making an unqualified owner result appear complete.
