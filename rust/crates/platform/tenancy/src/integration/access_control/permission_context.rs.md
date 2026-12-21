# Ownership

This file owns the permission context contract for Tenancy `integration/access_control`. The planned target `src/integration/access_control/permission_context.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1363.


Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1363; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For permission context, bind the integration / access control record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Reconciliation rule: Permission context references exact target organisation, Book and record category separately from membership classification.

# Integration

```text
current tenant scope and access decision
   ↓
permission context
   ↓
authorized scoped services and federated readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible permission context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Synthetic context M1 belongs to O1 while request references O2; show scope mismatch and no O2 record metadata.

Apply [T03](../../../TENANCY-ACCEPTANCE-167.md#t03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
