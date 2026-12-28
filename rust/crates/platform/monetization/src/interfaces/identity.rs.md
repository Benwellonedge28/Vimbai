<!-- Interfaces / identity; planned design only, no implementation claimed. -->

> **Not a separate Rust target.** The [master](../../MONETIZATION-DESIGN.md) declares only `src/integration/identity.rs`; its authoritative specification is
> [`src/integration/identity.rs`](../integration/identity.rs.md). Do not create `src/interfaces/identity.rs`. The text below is retained as supporting boundary notes only.

# Ownership

This file owns the identity contract for Monetization `interfaces`. The planned target `src/interfaces/identity.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 2083.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. For identity, pin the interfaces record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Interfaces / identity
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible identity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/interfaces/identity.rs, use an isolated fixture for this contract: For identity, pin the interfaces record, effective window and scope. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
