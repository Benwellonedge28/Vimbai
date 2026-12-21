<!-- Tenant discovery / tenant selection; planned design only, no implementation claimed. -->

# Ownership

This file owns the tenant selection contract for Tenancy `tenant_discovery`. The planned target `src/tenant_discovery/tenant_selection.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 977.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For tenant selection, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata. This is limited to administrative identifiers, evidence, read models and history. No membership, role, permission, or device state can be issued or changed here.

# Integration

~~~text
current tenant scope and access decision
   ↓
Tenant discovery / tenant selection
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible tenant selection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/tenant_discovery/tenant_selection.rs, use an isolated fixture for this contract: For tenant selection, pin current role, scope, decision edition and effective interval. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
