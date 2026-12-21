# Ownership

This file owns the promotions module surface contract for Monetization `promotions`. The planned target `src/promotions/mod.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1560.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. Expose the mapped local interfaces: `abuse_prevention.rs`, `activation.rs`, `agreement.rs`, `attribution.rs`, `beneficiary.rs`, `campaign.rs`, `coupon.rs`, `eligibility.rs`, `expiration.rs`, `fraud_detection.rs`, `gifts/`, `promotion.rs`, `redemption.rs`, `referral_code.rs`, `referral_link.rs`, `renewal.rs`, `repository.rs`, `reversal.rs`, `reward.rs`, `sponsor.rs`, `stacking.rs`, `termination.rs`, `vesting.rs`. Importing has no payment, authority, activation or execution side effects.

# Integration

```text
approved offer edition and selected billing scope
   ↓
promotions module surface
   ↓
checkout preview and reconciliation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible promotions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

## Module-specific acceptance gate

Pinned [owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1536); the target implementation file is planned, not present. Extend [M02](../../MONETIZATION-ACCEPTANCE-168.md#m02) using only isolated synthetic data.

The promotion facade routes a replay by exact acceptance identity, and a new intent by current scoped offer edition. After USD6 becomes current, replay of accepted USD5 returns its original reference once; a new stale USD5 request yields ReconfirmationRequired without an effect or provider call.

Record input revisions, observed result and independent owner effects. **NotRun.**
