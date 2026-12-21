<!-- Webhook Signature Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the webhook signature binding contract for Notifications `channels/webhook`. The pinned owner design declares `src/channels/webhook/webhook_signature_binding.rs` at line 1115.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Validate webhook signature binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Integration

~~~text
approved communication request and scoped endpoints
   ↓
Webhook Signature Binding
   ↓
approved delivery provider and outcome intake
~~~

# Scalability

No semantic limit is imposed on eligible webhook signature binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified provider acknowledges one message but does not verify delivery. Keep AcceptedUnconfirmed; a stale or disabled fallback endpoint cannot be selected. In the webhook signature binding projection, assert the precise module-specific invariant above and that no owner state is mutated by inspecting this result.
