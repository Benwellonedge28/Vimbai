# Ownership

This file owns the endpoint projection contract for Webhooks `endpoints/queries`. The planned target `src/endpoints/queries/endpoint_projection.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 513.

Exact planned location: [pinned master](../../../WEBHOOKS-DESIGN.md) line 513; design only, not implementation or execution evidence.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For endpoint projection, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

Reconciliation rule: Catalog projection distinguishes unrequested field from requested but unavailable observation without including sensitive configuration.

# Integration

```text
approved destination catalogue and current tenant subscriptions
   ↓
endpoint projection
   ↓
webhook admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible endpoint projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Project opaque ID and revision, status absent; expected explicit unobserved status and no secret or route detail.

Apply [W01](../../../WEBHOOKS-ACCEPTANCE-169.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
