# Ownership

This file owns the voucher contract for Monetization `payments/adapters`. The planned target `src/payments/adapters/voucher.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1442.

Exact planned location: [pinned master](../../../MONETIZATION-DESIGN.md) line 1442; design only, not implementation or execution evidence.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For voucher, pin the payments / adapters record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Voucher descriptor distinguishes reported offer metadata and observed status; listing a voucher does not award subscription benefits.

# Integration

```text
subscription schedule and verified merchant evidence
   ↓
voucher
   ↓
commercial reconciliation and independently owned merchant adapters
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible voucher work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two opaque voucher descriptors share an offer label; preserve unique identities and no granted benefits.

Apply [M04](../../../MONETIZATION-ACCEPTANCE-168.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
