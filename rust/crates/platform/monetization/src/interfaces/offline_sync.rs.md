<!-- Interfaces / offline sync; planned design only, no implementation claimed. -->

> **Not a separate Rust target.** The [master](../../MONETIZATION-DESIGN.md) declares only `src/integration/offline_sync.rs`; its authoritative specification is
> [`src/integration/offline_sync.rs`](../integration/offline_sync.rs.md). Do not create `src/interfaces/offline_sync.rs`. The text below is retained as supporting boundary notes only.

# Ownership

This file owns the offline sync contract for Monetization `interfaces`. The planned target `src/interfaces/offline_sync.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 2095.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. For offline sync, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Interfaces / offline sync
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible offline sync work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/interfaces/offline_sync.rs, use an isolated fixture for this contract: For offline sync, carry original identity, edition and accepted checkpoint. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
