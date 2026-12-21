<!-- Authority Validation completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the authority validation contract for Webhooks `endpoints/validation`. The pinned owner design declares `src/endpoints/validation/authority_validation.rs` at line 507.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For authority validation, record the endpoints / validation fact with effective scope and source edition. A request or transport result cannot advance independent business state.

# Integration

~~~text
approved destination catalogue and current tenant subscriptions
   ↓
Authority Validation completeness evidence
   ↓
webhook admission
~~~

# Scalability

No semantic limit is imposed on eligible authority validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A destination approved for Book A is not eligible for Book B even if event names match; no business data is sent. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `subscription_edition`, `owner_ref`, `policy_ref` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
