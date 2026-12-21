# Ownership

This file owns the endpoint status contract for Webhooks `endpoints`. The planned target `src/endpoints/endpoint_status.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 482.

Exact planned location: [pinned master](../../WEBHOOKS-DESIGN.md) line 482; design only, not implementation or execution evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For endpoint status, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

Reconciliation rule: Recorded endpoint status distinguishes administrative status and independently observed availability, without initiating any change.

# Integration

```text
approved destination catalogue and current tenant subscriptions
   ↓
endpoint status
   ↓
webhook admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible endpoint status work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Opaque E2 administratively inactive with availability unknown serializes inactive and unknown separately.

Apply [W01](../../WEBHOOKS-ACCEPTANCE-169.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
