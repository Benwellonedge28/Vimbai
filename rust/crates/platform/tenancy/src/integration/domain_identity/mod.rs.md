# Ownership

This file owns the integration / domain identity module surface contract for Tenancy `integration/domain_identity`. The planned target `src/integration/domain_identity/mod.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1356.

Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1356; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. Expose only these mapped local interfaces: `legal_identity_reference.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Domain identity facade retains legal identity reference independently from organisation membership and Book access; it asserts neither legal status nor permission. Direct child contracts: `legal_identity_reference.rs`.

# Integration

```text
current tenant scope and access decision
   ↓
integration / domain identity module surface
   ↓
authorized scoped services and federated readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible integration / domain identity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture economic subject D1 and membership M1 link by recorded reference, while Book read decision deny. Return authorised metadata only and no Book records.

Apply [T03](../../../TENANCY-ACCEPTANCE-167.md#t03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
