# Ownership

This file owns the integration module surface contract for Tenancy `integration`. The planned target `src/integration/mod.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1348.

Exact repository placement verified against [pinned master](../../TENANCY-DESIGN.md) line 1348 for `rust/crates/platform/tenancy/src/integration/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Only explicitly scoped results may leave a tenant. An alias or federation association does not authorize another tenant, and denial must not disclose protected resource metadata. Expose only these mapped local interfaces: `access_control/`, `books/`, `domain_identity/`, `platform_identity/`, `security/`. Importing the module changes no authority or durable state.

Reconciliation rule: Tenancy integration facade declares named owner-local interface families without executing access resolution or granting authority; opaque affiliation reference is not an independent access outcome.

Exact direct planned child contracts: `access_control/mod.rs.md`, `books/mod.rs.md`, `domain_identity/mod.rs.md`, `platform_identity/mod.rs.md`, `security/mod.rs.md`.

# Integration

```text
current tenant scope and access decision
   ↓
integration module surface
   ↓
authorized scoped services and federated readers
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrossTenantDenied`, `FederationUnqualified`, `ScopeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `resource_scope`, `authority_ref`, `federation_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Stub membership relation names an organization while a separate Book descriptor names independent ownership; facade preserves both without treating their shared label as a qualified affiliation or access decision.

Case trace: [t03](../../TENANCY-ACCEPTANCE-167.md#t03).

Apply [T03](../../TENANCY-ACCEPTANCE-167.md#t03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
