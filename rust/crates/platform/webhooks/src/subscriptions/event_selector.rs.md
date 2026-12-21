# Ownership

This file owns the event selector contract for Webhooks `subscriptions`. The planned target `src/subscriptions/event_selector.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 552.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 552; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For event selector, record the subscriptions fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: An event-subscription selector descriptor retains named category and revision independently of any observed matching or delivery.

# Integration

```text
approved destination catalogue and current tenant subscriptions
   ↓
event selector
   ↓
webhook admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible event selector work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional selector category OfficeReview edition 1 without matching event; show descriptor and unknown result.

Apply [W01](../../WEBHOOKS-ACCEPTANCE-169.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
