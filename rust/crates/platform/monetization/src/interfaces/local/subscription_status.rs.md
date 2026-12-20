<!-- Subscription Status; planned design only, no implementation claimed. -->

# Ownership

This file owns the subscription status contract for Monetization `interfaces/local`. The planned target `src/interfaces/local/subscription_status.rs` is declared in its pinned owner design, line 2060.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. For subscription status, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Subscription Status
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible subscription status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Payment confirmed for Book A cannot grant paid service to Book B. A support viewer may see a scoped diagnostic but cannot change the state or export private payment data. In the subscription status projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
