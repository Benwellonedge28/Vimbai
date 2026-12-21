<!-- Administration / separation of duties; planned design only, no implementation claimed. -->

# Ownership

This file owns the separation of duties contract for Monetization `administration/approvals`. The planned target `src/administration/approvals/separation_of_duties.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 2032.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting. No protected effect is executed here.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. For separation of duties, pin the administration / approvals record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. This is a descriptive commercial catalogue or status record; no subscription purchase, charge, entitlement grant or cash movement follows from it.

# Integration

~~~text
authorized commercial state and verified policy decisions
   ↓
Administration / separation of duties
   ↓
book-scoped diagnostics and acceptance owners
~~~

# Scalability

No semantic limit is imposed on eligible separation of duties work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/administration/approvals/separation_of_duties.rs, use an isolated fixture for this contract: For separation of duties, pin the administration / approvals record, effective window and scope. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
