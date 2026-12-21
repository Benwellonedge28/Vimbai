<!-- Resources / traversal budget binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the traversal budget binding contract for Tenancy `resources`. The planned target `src/resources/traversal_budget_binding.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1404.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For traversal budget binding, bind the resources record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. This is limited to administrative identifiers, evidence, read models and history. No membership, role, permission, or device state can be issued or changed here.

# Integration

~~~text
current tenant scope and access decision
   ↓
Resources / traversal budget binding
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible traversal budget binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/resources/traversal_budget_binding.rs, use an isolated fixture for this contract: For traversal budget binding, bind the resources record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
