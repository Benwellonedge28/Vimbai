# Ownership

This file owns the fraud detection contract for Monetization `referrals`. The planned target `src/referrals/fraud_detection.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1556.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1556](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1556).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For fraud detection, pin the referrals record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Referral review record scopes original referral/reward observation identity, offering edition and opaque supplied review result. Preserve historic offer amount/expiry as input metadata, but do not detect fraud, accuse, activate offers or issue rewards.

# Integration

```text
approved offer edition and selected billing scope
   ↓
fraud detection
   ↓
checkout preview and reconciliation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible fraud detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OfferExpired`, `UnsupportedCurrency`, `EditionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `offer_id`, `profile_ref`, `currency`, `exact_amount`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M02](../../MONETIZATION-ACCEPTANCE-168.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock referral descriptors share marketing-label code but differ original referral IDs and offer editions; one review pointer pending. Reader retains both without detection, reward or charge.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m02`. This is design qualification only; execution and owner acceptance remain NotRun.
