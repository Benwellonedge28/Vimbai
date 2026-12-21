<!-- Commercial metrics / resource cost; planned design only, no implementation claimed. -->

# Ownership

This file owns the resource cost contract for Monetization `commercial_metrics/economics`. The planned target `src/commercial_metrics/economics/resource_cost.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 2005.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For resource cost, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
approved offer edition and selected billing scope
   ↓
Commercial metrics / resource cost
   ↓
checkout preview and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible resource cost work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/commercial_metrics/economics/resource_cost.rs, use an isolated fixture for this contract: For resource cost, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
