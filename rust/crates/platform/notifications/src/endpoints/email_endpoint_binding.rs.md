# Ownership

This file owns the email endpoint binding contract for Notifications `endpoints`. The planned target `src/endpoints/email_endpoint_binding.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1219.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Carry email endpoint binding with the exact qualified endpoints record. Do not infer another scope, source revision or owner outcome.

An email endpoint observation carries the intended recipient and verified edition, not a proof of receipt.

# Integration

```text
approved communication request and scoped endpoints
   ↓
email endpoint binding
   ↓
approved delivery provider and outcome intake
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible email endpoint binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic address fixture changes revision 1 to 2; notification history remains linked to original edition 1 with no external receipt.

Apply [M](../../NOTIFICATIONS-ACCEPTANCE-155.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
