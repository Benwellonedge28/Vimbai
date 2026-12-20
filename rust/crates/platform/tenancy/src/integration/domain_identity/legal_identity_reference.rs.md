<!-- Tenancy legal identity reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the legal identity reference contract for Tenancy `integration/domain_identity`. The planned target `src/integration/domain_identity/legal_identity_reference.rs` appears in the pinned master at source line 1357.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For legal identity reference, bind the integration / domain identity record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
current tenant scope and access decision
   ↓
Tenancy legal identity reference
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible legal identity reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two tenants have identical Book and user labels; a cross-tenant query is denied without revealing protected titles or existence. Separately verify this legal identity reference read model reports unavailable rather than making an unqualified owner result appear complete.
