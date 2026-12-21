<!-- Distribution / commission; planned design only, no implementation claimed. -->

# Ownership

This file owns the commission contract for Monetization `distribution/settlement`. The planned target `src/distribution/settlement/commission.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1631.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For commission, pin the distribution / settlement record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
approved offer edition and selected billing scope
   ↓
Distribution / commission
   ↓
checkout preview and reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible commission work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/distribution/settlement/commission.rs, use an isolated fixture for this contract: For commission, pin the distribution / settlement record, effective window and scope. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
