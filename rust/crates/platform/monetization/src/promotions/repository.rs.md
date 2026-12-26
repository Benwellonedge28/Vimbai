# Ownership

This file owns the repository contract for Monetization `promotions`. The planned target `src/promotions/repository.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1545.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Display exact currency, interval, basis and expiry. Marketing preview does not create an invoice, subscription, grant, or authorization; historical accepted offers retain their edition. For repository, pin the promotions record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

# Integration

```text
approved offer edition and selected billing scope
   ↓
repository
   ↓
checkout preview and reconciliation
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

Pinned [owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1545); the target implementation file is planned, not present. Extend [M02](../../MONETIZATION-ACCEPTANCE-168.md#m02) using only isolated synthetic data.

Store an immutable tuple of scope, offer identity, revision, exact currency/amount, interval and window, plus a separate acceptance record. After publishing USD6, the old acceptance dereferences USD5 and latest reads USD6. Retrying publication does not create another revision or acceptance.

Record input revisions, observed result and independent owner effects. **NotRun.**
