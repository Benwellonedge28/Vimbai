<!-- Federation / participation validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the participation validation contract for Tenancy `federation/participation`. The planned target `src/federation/participation/participation_validation.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1058.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For participation validation, bind the federation / participation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Only scoped descriptive evidence and history are in this boundary. It cannot modify permission, role, device, or lifecycle authority.

# Integration

~~~text
current tenant scope and access decision
   ↓
Federation / participation validation
   ↓
authorized scoped services and federated readers
~~~

# Scalability

No semantic limit is imposed on eligible participation validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/federation/participation/participation_validation.rs, use an isolated fixture for this contract: For participation validation, bind the federation / participation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
