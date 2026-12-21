# Ownership

This file owns the trial contract for Monetization `interfaces/remote`. The planned target `src/interfaces/remote/trial.rs` appears in the [pinned master](../../../MONETIZATION-DESIGN.md) at source line 2069.

Exact repository placement verified against [pinned master](../../../MONETIZATION-DESIGN.md) line 2069 for `rust/crates/platform/monetization/src/interfaces/remote/trial.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Separate administrative views, evidence and grants. Notification delivery or support override does not prove payment or role; synthetic tests do not contact real processors. Qualify eligibility and activation separately. A selected trial scope includes the exact Book and plan edition and does not authorize a charge or a different Book entitlement.

Reconciliation rule: Trial metadata differentiates an offered trial, application of an owner eligibility result and observed start, and does not interpret any trial descriptor as a payment.

# Integration

```text
authorized commercial state and verified policy decisions
   ↓
trial
   ↓
book-scoped diagnostics and acceptance owners
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible trial work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `UnverifiedEvidence`, `DeliveryUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_event_id`, `book_id`, `reason_code`, `policy_revision`, `delivery_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One synthetic trial offer reports eligible, but no observed start; another offer reports start without qualification reference. Both reports remain distinct, with no completed activation or charge.

Case trace: [m07](../../../MONETIZATION-ACCEPTANCE-168.md#m07).

Apply [M07](../../../MONETIZATION-ACCEPTANCE-168.md#m07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
