# Ownership

This file owns the verification contract for Monetization `payments/verification`. The planned target `src/payments/verification/verification.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 1422.

Exact owning design pin: [rust/crates/platform/monetization/MONETIZATION-DESIGN.md:1422](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/monetization/MONETIZATION-DESIGN.md#L1422).

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Invoice creation, payment confirmation and entitlement activation are separate. Never transfer or custody customer Book funds; match immutable merchant invoice amount/currency and event identity before activation. For verification, pin the payments / verification record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Record-only boundary preserves supplied payment review/evidence result pointer and exact original observation edition, not verifier operation or independent settlement inference. A catalogue or observation reference cannot grant rights, perform payment, authorize an operation or change recorded outcome; keep exact source identity, edition and supplied evidence coverage.

# Integration

```text
subscription schedule and verified merchant evidence
   ↓
verification
   ↓
commercial reconciliation and independently owned merchant adapters
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two mock payment evidence results share accepted label but one lacks independent receipt reference. Reader reports unresolved settlement separately and no verification or payment.

Original acceptance trace: `rust/crates/platform/monetization/MONETIZATION-ACCEPTANCE-168.md#m04`. This is design qualification only; execution and owner acceptance remain NotRun.
