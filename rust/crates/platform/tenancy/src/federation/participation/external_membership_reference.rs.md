<!-- Tenancy external membership reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the external membership reference contract for Tenancy `federation/participation`. The planned target `src/federation/participation/external_membership_reference.rs` appears in the pinned master at source line 1056.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For external membership reference, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

# Integration

~~~text
current tenant scope and access decision
   ↓
Tenancy external membership reference
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible external membership reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two tenants have identical Book and user labels; a cross-tenant query is denied without revealing protected titles or existence. Separately verify this external membership reference read model reports unavailable rather than making an unqualified owner result appear complete.
