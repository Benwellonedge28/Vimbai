# Ownership

This file owns the engine contract for Monetization `billing`. The planned target `src/billing/engine.rs` appears in the [pinned master](../../MONETIZATION-DESIGN.md) at source line 1350.

Exact repository placement verified against [pinned master](../../MONETIZATION-DESIGN.md) line 1350 for `rust/crates/platform/monetization/src/billing/engine.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For engine, pin the billing record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Reconciliation rule: Billing result observations preserve exact currency, recorded invoice reference and observed commercial status as separate evidence.

# Integration

```text
subscription schedule and verified merchant evidence
   ↓
engine
   ↓
commercial reconciliation and independently owned merchant adapters
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible engine work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `InvoiceMismatch`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `invoice_id`, `subscription_id`, `provider_event_id`, `amount_currency`, `settlement_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For mock invoice descriptors both USD5 and ZWG5 share reference text, but differ in currency and owner identifier; diagnostic lists them separately and claims no charge or entitlement.

Case trace: [m04](../../MONETIZATION-ACCEPTANCE-168.md#m04).

Apply [M04](../../MONETIZATION-ACCEPTANCE-168.md#m04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
