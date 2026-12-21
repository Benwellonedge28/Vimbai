<!-- Commercial metrics / acquisition cost; planned design only, no implementation claimed. -->

# Ownership

This file owns the acquisition cost contract for Monetization `commercial_metrics/economics`. The planned target `src/commercial_metrics/economics/acquisition_cost.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 2003.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For acquisition cost, pin the commercial metrics / economics record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
approved offer edition and selected billing scope
   ↓
Commercial metrics / acquisition cost
   ↓
checkout preview and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible acquisition cost work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/commercial_metrics/economics/acquisition_cost.rs, use an isolated fixture for this contract: For acquisition cost, pin the commercial metrics / economics record, effective window and scope. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
