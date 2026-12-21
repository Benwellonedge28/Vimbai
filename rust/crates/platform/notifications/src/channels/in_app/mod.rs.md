# Ownership

This file owns the channels / in app module surface contract for Notifications `channels/in_app`. The planned target `src/channels/in_app/mod.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1076.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Expose only declared child interfaces: `in_app_receipt.rs`, `inbox_delivery.rs`, `local_notification_binding.rs`, `realtime_signal_binding.rs`. Import does not render, publish, transmit or grant access.

Local inbox persistence and user-read observation are distinct records even for one notification.

# Integration

```text
approved communication request and scoped endpoints
   ↓
channels / in app module surface
   ↓
approved delivery provider and outcome intake
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible channels / in app module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An inbox record N1 is stored with receipt R1 but no user-read observation; projection remains unread.

Apply [M](../../../NOTIFICATIONS-ACCEPTANCE-155.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
