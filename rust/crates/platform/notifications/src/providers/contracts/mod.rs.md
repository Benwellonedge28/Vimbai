# Ownership

This file owns the providers / contracts module surface contract for Notifications `providers/contracts`. The planned target `src/providers/contracts/mod.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1179.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Expose only declared child interfaces: `delivery_provider.rs`, `delivery_request.rs`, `provider_error.rs`, `provider_receipt.rs`, `provider_response.rs`. Import does not render, publish, transmit or grant access.

Provider contract projections expose type descriptors, request references, error observations and responses as independent records.

# Integration

```text
approved communication request and scoped endpoints
   ↓
providers / contracts module surface
   ↓
approved delivery provider and outcome intake
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible providers / contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic accepted response A and failed response B remain distinct with their original request IDs and receipt state.

Apply [M](../../../NOTIFICATIONS-ACCEPTANCE-155.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
