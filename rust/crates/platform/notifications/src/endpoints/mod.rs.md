# Ownership

This file owns the endpoints module surface contract for Notifications `endpoints`. The planned target `src/endpoints/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1215.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1215](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1215).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Expose only declared child interfaces: `device_endpoint_binding.rs`, `email_endpoint_binding.rs`, `endpoint_availability.rs`, `endpoint_capability.rs`, `endpoint_context.rs`, `endpoint_privacy.rs`, `endpoint_reference.rs`, `endpoint_revocation_binding.rs`, `endpoint_verification_binding.rs`, `messaging_endpoint_binding.rs`, `phone_endpoint_binding.rs`, `webhook_endpoint_binding.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** Endpoint facade exposes named endpoint descriptor and independent availability, verification-reference and privacy-observation interfaces, with no endpoint contact, registration or identity action on import. Direct owner-local child contracts: `device_endpoint_binding.rs.md`, `email_endpoint_binding.rs.md`, `endpoint_availability.rs.md`, `endpoint_capability.rs.md`, `endpoint_context.rs.md`, `endpoint_privacy.rs.md`, `endpoint_reference.rs.md`, `endpoint_revocation_binding.rs.md`, `endpoint_verification_binding.rs.md`, `messaging_endpoint_binding.rs.md`, `phone_endpoint_binding.rs.md`, `webhook_endpoint_binding.rs.md`.

# Integration

```text
approved communication request and scoped endpoints
   ↓
endpoints module surface
   ↓
approved delivery provider and outcome intake
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible endpoints module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [M](../../NOTIFICATIONS-ACCEPTANCE-155.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two mock endpoint descriptors share display label and have distinct endpoint references; only one has availability report. Catalogue preserves distinct IDs, unresolved availability for the other, and no private endpoint details.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
