# Ownership

This file owns the chargeback contract for Monetization `payments/disputes`. The planned target `src/payments/disputes/chargeback.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1434.

Exact planned location: [pinned master](../../../MONETIZATION-DESIGN.md) line 1434; design only, not implementation or execution evidence.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For chargeback, preserve exact amount, explicit currency, merchant reference and authorized edition. Evidence of confirmed provider fact, allocation and journal recording must remain separate.

Reconciliation rule: Chargeback record retains reported dispute identity and original payment reference separately; reported status is not proof of settled reversal.

# Integration

```text
subscription schedule and verified merchant evidence
   ↓
chargeback
   ↓
commercial reconciliation and independently owned merchant adapters
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible chargeback work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Case D1 reported opened for P1, no settlement receipt; preserve open case and unverified financial effect.

Apply [M04](../../../MONETIZATION-ACCEPTANCE-168.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
