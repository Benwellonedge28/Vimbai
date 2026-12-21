# Ownership

This file owns the confirmation contract for Monetization `payments/checkout`. The planned target `src/payments/checkout/confirmation.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1417.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For confirmation, pin the payments / checkout record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

# Integration

```text
subscription schedule and verified merchant evidence
   ↓
confirmation
   ↓
commercial reconciliation and independently owned merchant adapters
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible confirmation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M04](../../../MONETIZATION-ACCEPTANCE-168.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1417). This file documents a planned module, not current runtime behavior. Extend [M04](../../../MONETIZATION-ACCEPTANCE-168.md#m04) with an isolated synthetic fixture:

A local Paid label without independent in-scope receipt remains unresolved. Replay of original test receipt returns one qualified confirmation; changed evidence conflicts. Checkout confirmation itself neither activates premium nor transfers money.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
