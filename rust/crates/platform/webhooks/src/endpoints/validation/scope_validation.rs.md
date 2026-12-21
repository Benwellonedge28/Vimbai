# Ownership

This file owns the scope validation contract for Webhooks `endpoints/validation`. The planned target `src/endpoints/validation/scope_validation.rs` appears in the [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 504.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:504](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L504).

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Webhook subscriptions are scoped to approved destinations and events. Registration, routing and current authority are separate; revocation stops release. For scope validation, use registered scope and independently approved destination with current authority. A user-supplied string cannot widen audience or activate execution.

**File-specific invariant:** Endpoint scope validation requires matching independent owner-supplied scope result; absent or mismatched scope evidence returns refusal and no endpoint effect.

# Integration

```text
approved destination catalogue and current tenant subscriptions
   ↓
scope validation
   ↓
webhook admission
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible scope validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ScopeMismatch`, `SubscriptionInactive`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `destination_id`, `subscription_edition`, `tenant_id`, `owner_ref`, `policy_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [W01](../../../WEBHOOKS-ACCEPTANCE-169.md#w01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture request under Book A uses descriptor belonging to Book B; supplied scope observation names B only. Return ScopeMismatch and no endpoint contacted or modified.

Original acceptance trace: `rust/crates/platform/webhooks/WEBHOOKS-ACCEPTANCE-169.md#w01`. This is design qualification only; execution and owner acceptance remain NotRun.
