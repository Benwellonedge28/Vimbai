<!-- Src Boundaries interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `boundary_resolution.rs`, `boundary_transition.rs`, `boundary_validation.rs`, `cross_boundary_reference.rs`, `independent_book_boundary.rs`, `organisation_boundary.rs`, `resource_boundary.rs`, `tenant_boundary.rs`. The pinned owner design declares `src/boundaries/mod.rs` at line 821.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. Expose only these mapped local interfaces: `boundary_resolution.rs`, `boundary_transition.rs`, `boundary_validation.rs`, `cross_boundary_reference.rs`, `independent_book_boundary.rs`, `organisation_boundary.rs`, `resource_boundary.rs`, `tenant_boundary.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `boundary_resolution.rs`, `boundary_transition.rs`, `boundary_validation.rs`, `cross_boundary_reference.rs`, `independent_book_boundary.rs`, `organisation_boundary.rs`, `resource_boundary.rs`, `tenant_boundary.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current tenant scope and access decision
   ↓
Src Boundaries interface composition
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible boundaries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two tenants have identical Book and user labels; a cross-tenant query is denied without revealing protected titles or existence. For this module, compare closure over `boundary_resolution.rs`, `boundary_transition.rs`, `boundary_validation.rs`, `cross_boundary_reference.rs`, `independent_book_boundary.rs`, `organisation_boundary.rs`, `resource_boundary.rs`, `tenant_boundary.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
