<!-- Rate Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the rate evidence contract for Monetization `pricing/currency`. The pinned owner design declares `src/pricing/currency/rate_evidence.rs` at line 1099.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For rate evidence, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits.

# Integration

~~~text
approved offer edition and selected billing scope
   ↓
Rate Evidence
   ↓
checkout preview and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible rate evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A quoted USD5 plan changes to USD6 before further purchases. Existing accepted USD5 remains documented; new checkout requires an updated confirmed offer. For the rate evidence boundary, assert the named invariant without changing owner state; record missing coverage separately.
