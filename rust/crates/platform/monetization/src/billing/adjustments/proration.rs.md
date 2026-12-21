# Ownership

This file owns the proration contract for Monetization `billing/adjustments`. The planned target `src/billing/adjustments/proration.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at pinned source line 1380.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For proration, pin the billing / adjustments record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

A preview pins interval convention and plan edition, with an explicit final rounding step; changed quotes cannot silently trigger billing.

# Integration

```text
subscription schedule and verified merchant evidence
   ↓
proration
   ↓
commercial reconciliation and independently owned merchant adapters
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible proration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Preview a USD 6 thirty-day interval covering ten eligible days using its pinned plan. Observe USD 2 preview only; an intervening price edit leaves this preview unchanged.

Original acceptance context: Apply [M04](../../../MONETIZATION-ACCEPTANCE-168.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
