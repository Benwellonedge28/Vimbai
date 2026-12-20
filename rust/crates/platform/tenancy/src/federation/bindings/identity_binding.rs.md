<!-- Federation / identity binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the identity binding contract for Tenancy `federation/bindings`. The planned target `src/federation/bindings/identity_binding.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1063.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For identity binding, bind the federation / bindings record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Only scoped descriptive evidence and history are in this boundary. It cannot modify permission, role, device, or lifecycle authority.

# Integration

~~~text
current tenant scope and access decision
   ↓
Federation / identity binding
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible identity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/federation/bindings/identity_binding.rs, use an isolated fixture for this contract: For identity binding, bind the federation / bindings record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
