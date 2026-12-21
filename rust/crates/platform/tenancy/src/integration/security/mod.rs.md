# Ownership

This file owns the integration / security module surface contract for Tenancy `integration/security`. The planned target `src/integration/security/mod.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 1366.

Exact planned placement: [pinned master](../../../TENANCY-DESIGN.md) at source line 1366; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. Expose only these mapped local interfaces: `membership_evidence_binding.rs`, `obligation_binding.rs`, `tenant_security_context.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: The scoped metadata facade composes membership evidence, obligation and tenant context as independent owner references, not an authority decision. Direct child contracts: `membership_evidence_binding.rs`, `obligation_binding.rs`, `tenant_security_context.rs`.

# Integration

```text
current tenant scope and access decision
   ↓
integration / security module surface
   ↓
authorized scoped services and federated readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible integration / security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture tenant T1 membership reference present and review requirement outstanding, current owner decision unresolved. Display unresolved status with no protected record fields.

Apply [T03](../../../TENANCY-ACCEPTANCE-167.md#t03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
