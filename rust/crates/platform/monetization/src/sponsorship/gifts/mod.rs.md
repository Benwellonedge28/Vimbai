# Ownership

This file owns the sponsorship / gifts module surface contract for Monetization `sponsorship/gifts`. The planned target `src/sponsorship/gifts/mod.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1568.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. Expose the mapped local interfaces: `expiration.rs`, `gift_subscription.rs`, `redemption.rs`, `verification.rs`. Importing has no payment, authority, activation or execution side effects.

Reconciliation rule: Gift module surface composes exactly the four mapped child descriptors; no imported module performs activation, award or external payment.

# Integration

```text
approved offer edition and selected billing scope
   ↓
sponsorship / gifts module surface
   ↓
checkout preview and reconciliation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible sponsorship / gifts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic gift G1 has offer edition E1, reported pending use and elapsed expiration; exact four child contracts preserve those independent records and no benefit inferred.

Apply [M02](../../../MONETIZATION-ACCEPTANCE-168.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
