# Ownership

This file owns the invariants contract for Webhooks `foundation`. The planned target `src/foundation/invariants.rs` appears in the [pinned master](../../WEBHOOKS-DESIGN.md) at source line 432.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 432; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For invariants, record the foundation fact with effective scope and source edition. A request or transport result cannot advance independent business state.

Reconciliation rule: Foundational representation invariants preserve distinct event, delivery and attempt identities in local fixture records.

# Integration

```text
approved destination catalogue and current tenant subscriptions
   ↓
invariants
   ↓
webhook admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible invariants work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Represent fictional event E1, delivery D1 and attempt A1; verify three separate IDs and no inferred recipient outcome.

Apply [W01](../../WEBHOOKS-ACCEPTANCE-169.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
