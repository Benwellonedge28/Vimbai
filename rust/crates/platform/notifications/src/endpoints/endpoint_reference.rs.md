<!-- Endpoint Reference evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the endpoint reference contract for Notifications `endpoints`. The pinned owner design declares `src/endpoints/endpoint_reference.rs` at line 1216.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

A channel or provider is selected only under current policy and approved scope. Request acceptance is not proof of final or intended-recipient delivery. External transport, inbox write and human read are separate states. Do not fall back to another recipient or channel implicitly. Validate endpoint reference against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Integration

~~~text
approved communication request and scoped endpoints
   ↓
Endpoint Reference evidence shape
   ↓
approved delivery provider and outcome intake
~~~

# Scalability

No semantic limit is imposed on eligible endpoint reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityMissing`, `ChannelDenied`, `ProviderUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ProviderId`, `Channel`, `CapabilityEdition`, `RecipientRef`, `EndpointRef`, `NotificationId`, `OperationId`, `ProviderOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified provider acknowledges one message but does not verify delivery. Keep AcceptedUnconfirmed; a stale or disabled fallback endpoint cannot be selected. Independently at this leaf, exercise the declared output fields: Keep the qualified ProviderOutcome for edition A. When edition B is staged but has no independent source result, return B as unqualified in ProviderOutcome; matching displayed values do not move the old evidence to B. Observe no owner write.
