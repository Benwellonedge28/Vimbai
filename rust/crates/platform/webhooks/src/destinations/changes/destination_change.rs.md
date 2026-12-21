# Ownership

This file owns the destination change contract for Webhooks `destinations/changes`. The planned target `src/destinations/changes/destination_change.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 863.

Exact planned placement: [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 863; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For destination change, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

Reconciliation rule: Administrative destination change metadata preserves previous and proposed descriptor revisions separately from confirmed change status.

# Integration

```text
approved destination catalogue and current tenant subscriptions
   ↓
destination change
   ↓
webhook admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible destination change work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read fictional placeholder destination descriptor revision 1 and proposed revision 2; retain version 1 in historical records and proposed 2 unconfirmed.

Apply [W01](../../../WEBHOOKS-ACCEPTANCE-169.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
