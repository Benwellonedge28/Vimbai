# Ownership

This file owns the promotion contract for Monetization `promotions`. The planned target `src/promotions/promotion.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1538.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For promotion, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records.

A promotion is a proposed adjustment with an explicit edition, applicability and exact amount, not evidence of settlement.

# Integration

```text
approved offer edition and selected billing scope
   ↓
promotion
   ↓
checkout preview and reconciliation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible promotion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD1 edition P1 preview against USD6 yields USD5 with no paid invoice; later P2 does not rewrite the P1 preview record.

Apply [M02](../../MONETIZATION-ACCEPTANCE-168.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
