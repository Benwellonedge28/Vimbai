<!-- Activate New Profile; planned design only, no implementation claimed. -->

# Ownership

This file owns the activate new profile verification fixture for Monetization `tests/extensibility`. The pinned owner design declares `tests/extensibility/activate_new_profile.rs` at line 2373.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. Use isolated synthetic activate new profile fixtures and check scoped outcomes plus no unintended owner changes. Timing or simulation does not qualify production.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Activate New Profile
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible activate new profile work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Payment confirmed for Book A cannot grant paid service to Book B. A support viewer may see a scoped diagnostic but cannot change the state or export private payment data. For the activate new profile boundary, assert the named invariant without changing owner state; record missing coverage separately.
