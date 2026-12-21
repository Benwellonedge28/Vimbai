# Ownership

This file owns the providers module surface contract for Notifications `providers`. The planned target `src/providers/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1163.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1163](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1163).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Expose only declared child interfaces: `compatibility/`, `contracts/`, `outcomes/`, `provider_capability.rs`, `provider_context.rs`, `provider_descriptor.rs`, `provider_registry.rs`, `selection/`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** Provider facade declares local catalogue and qualification references without making a provider call. Missing matching scope and availability evidence leaves provider unavailable, not a default route. Direct owner-local child contracts: `compatibility/mod.rs.md`, `contracts/mod.rs.md`, `outcomes/mod.rs.md`, `provider_capability.rs.md`, `provider_context.rs.md`, `provider_descriptor.rs.md`, `provider_registry.rs.md`, `selection/mod.rs.md`.

# Integration

```text
approved communication request and scoped endpoints
   ↓
providers module surface
   ↓
approved delivery provider and outcome intake
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible providers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy provider P2 lacks current qualification while P1 has historical observation only. No provider selected or contacted; unknown status remains explicit.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#m`. This is design qualification only; execution and owner acceptance remain NotRun.
