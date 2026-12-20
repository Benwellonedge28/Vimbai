<!-- Authentication Evidence Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the authentication evidence binding contract for Tenancy `integration/platform_identity`. The pinned owner design declares `src/integration/platform_identity/authentication_evidence_binding.rs` at line 1353.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For authentication evidence binding, bind the integration / platform identity record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
current tenant scope and access decision
   ↓
Authentication Evidence Binding
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible authentication evidence binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have identical Book and user labels; a cross-tenant query is denied without revealing protected titles or existence. For the authentication evidence binding boundary, assert the named invariant without changing owner state; record missing coverage separately.
