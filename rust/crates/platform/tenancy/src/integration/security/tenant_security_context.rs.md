# Ownership

This file owns the tenant security context contract for Tenancy `integration/security`. The planned target `src/integration/security/tenant_security_context.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1367.


Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1367; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. For tenant security context, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

Reconciliation rule: A read-side context carries only the exact scoped tenant and decision reference from its authority and cannot qualify another tenant through a matching label.

# Integration

```text
current tenant scope and access decision
   ↓
tenant security context
   ↓
authorized scoped services and federated readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible tenant security context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Two organisations labeled Office belong to T1 and T2. T1 decision does not qualify T2 report, so T2 result omits record metadata.

Apply [T03](../../../TENANCY-ACCEPTANCE-167.md#t03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
