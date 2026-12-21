# Ownership

This file owns the integration / access control module surface contract for Tenancy `integration/access_control`. The planned target `src/integration/access_control/mod.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1360.

Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1360; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. Expose only these mapped local interfaces: `membership_attributes.rs`, `permission_context.rs`, `role_assignment_reference.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Access-control integration facade maps membership attributes, scoped permission context and role assignment references as distinct metadata records without issuing access grants. Direct child contracts: `membership_attributes.rs`, `permission_context.rs`, `role_assignment_reference.rs`.

# Integration

```text
current tenant scope and access decision
   ↓
integration / access control module surface
   ↓
authorized scoped services and federated readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible integration / access control module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock membership M belongs O1; role assignment R references O2, while O1 read decision absent. Keep scope mismatch and do not display protected Book records.

Apply [T03](../../../TENANCY-ACCEPTANCE-167.md#t03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
