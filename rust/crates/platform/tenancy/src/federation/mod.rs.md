<!-- Src Federation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `external_tenant_reference.rs`, `federation_reference.rs`, `federation_registry.rs`, `federation_relationship.rs`, `federation_status.rs`, `namespace_resolution.rs`. The pinned owner design declares `src/federation/mod.rs` at line 1046.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. Expose only these mapped local interfaces: `bindings/`, `external_tenant_reference.rs`, `federation_reference.rs`, `federation_registry.rs`, `federation_relationship.rs`, `federation_status.rs`, `lifecycle/`, `namespace_resolution.rs`, `participation/`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `external_tenant_reference.rs`, `federation_reference.rs`, `federation_registry.rs`, `federation_relationship.rs`, `federation_status.rs`, `namespace_resolution.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current tenant scope and access decision
   ↓
Src Federation interface composition
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible federation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have identical Book and user labels; a cross-tenant query is denied without revealing protected titles or existence. For this module, compare closure over `external_tenant_reference.rs`, `federation_reference.rs`, `federation_registry.rs`, `federation_relationship.rs`, `federation_status.rs`, `namespace_resolution.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
