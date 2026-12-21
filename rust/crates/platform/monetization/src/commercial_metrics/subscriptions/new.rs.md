# Ownership

This file owns the new contract for Monetization `commercial_metrics/subscriptions`. The planned target `src/commercial_metrics/subscriptions/new.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at pinned source line 1986.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For new, pin the commercial metrics / subscriptions record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

A new subscription event contributes once by original business identity; a plan change to the same subscription is a different category.

# Integration

```text
approved offer edition and selected billing scope
   ↓
new
   ↓
checkout preview and reconciliation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible new work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Replay A’s creation twice and record A’s later plan change. Output one new subscription and one plan change rather than three new subscriptions.

Original acceptance context: Apply [M02](../../../MONETIZATION-ACCEPTANCE-168.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
