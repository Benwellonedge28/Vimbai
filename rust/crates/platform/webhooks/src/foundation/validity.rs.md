# Ownership

This file owns the validity contract for Webhooks `foundation`. The planned target `src/foundation/validity.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 430.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 430; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For validity, record the foundation fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: A local descriptor validity observation pertains to schema and fields, not actual delivery or observed result.

# Integration

```text
approved destination catalogue and current tenant subscriptions
   ↓
validity
   ↓
webhook admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible validity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Validate fictional descriptor D1 with valid required fields and no result observation; show valid descriptor and delivery unknown.

Apply [W01](../../WEBHOOKS-ACCEPTANCE-169.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
