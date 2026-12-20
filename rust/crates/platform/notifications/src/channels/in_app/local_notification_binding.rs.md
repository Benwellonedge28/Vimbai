<!-- Notifications local notification binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the local notification binding contract for Notifications `channels/in_app`. The planned target `src/channels/in_app/local_notification_binding.rs` appears in the pinned master at source line 1079.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider; no action dispatch, authority change, live mutation or financial effect.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Carry local notification binding with the exact qualified channels / in app record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
approved communication request and scoped endpoints
   ↓
Notifications local notification binding
   ↓
approved delivery provider and outcome intake
~~~

# Scalability

No semantic limit is imposed on eligible local notification binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A qualified provider acknowledges one message but does not verify delivery. Keep AcceptedUnconfirmed; a stale or disabled fallback endpoint cannot be selected. Separately verify this local notification binding read model reports unavailable rather than making an unqualified owner result appear complete.
