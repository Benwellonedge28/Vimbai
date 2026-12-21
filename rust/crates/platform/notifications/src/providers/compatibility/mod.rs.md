<!-- Src Providers Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capability_mapping.rs`, `provider_mapping.rs`, `provider_verification.rs`, `receipt_mapping.rs`. The pinned owner design declares `src/providers/compatibility/mod.rs` at line 1196.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Expose only declared child interfaces: `capability_mapping.rs`, `provider_mapping.rs`, `provider_verification.rs`, `receipt_mapping.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `capability_mapping.rs`, `provider_mapping.rs`, `provider_verification.rs`, `receipt_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved communication request and scoped endpoints
   ↓
Src Providers Compatibility interface composition
   ↓
approved delivery provider and outcome intake
~~~

# Scalability

No semantic limit is imposed on eligible providers / compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified provider acknowledges one message but does not verify delivery. Keep AcceptedUnconfirmed; a stale or disabled fallback endpoint cannot be selected. For this module, compare closure over `capability_mapping.rs`, `provider_mapping.rs`, `provider_verification.rs`, `receipt_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
