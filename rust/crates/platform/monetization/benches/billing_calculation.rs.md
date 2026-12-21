# Ownership

This file owns the billing calculation contract for Monetization `benches`. The planned target `benches/billing_calculation.rs` appears in the [pinned master](../MONETIZATION-DESIGN.md) at source line 2416.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. Use isolated synthetic billing calculation fixtures and check scoped outcomes plus no unintended owner changes. Timing or simulation does not qualify production.

Compare the exact components of synthetic quoted totals independently of measured throughput.

# Integration

```text
authorized commercial state and verified policy decisions
   ↓
billing calculation
   ↓
book-scoped diagnostics and acceptance owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible billing calculation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Inputs 4 and 6 give total 10; an implementation returning the same total with swapped source IDs fails correctness.

Apply [M07](../MONETIZATION-ACCEPTANCE-168.md#m07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
