# Ownership

This file owns the tenants module surface contract for Tenancy `tenants`. The planned target `src/tenants/mod.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 360.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:360](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L360).

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. Expose only these mapped local interfaces: `tenant.rs`, `tenant_descriptor.rs`, `tenant_namespace.rs`, `tenant_projection.rs`, `tenant_reference.rs`, `tenant_registry.rs`, `tenant_resolution.rs`, `tenant_revision.rs`, `tenant_status.rs`, `tenant_validation.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Expose exactly these owner-local direct contracts: tenant.rs, tenant_descriptor.rs, tenant_namespace.rs, tenant_projection.rs, tenant_reference.rs, tenant_registry.rs, tenant_resolution.rs, tenant_revision.rs, tenant_status.rs, tenant_validation.rs; complete declaration closure preserves interfaces and scope, not authorization issuance, current membership, execution or owner effect. Direct owner-local child contracts: `tenant.rs.md`, `tenant_descriptor.rs.md`, `tenant_namespace.rs.md`, `tenant_projection.rs.md`, `tenant_reference.rs.md`, `tenant_registry.rs.md`, `tenant_resolution.rs.md`, `tenant_revision.rs.md`, `tenant_status.rs.md`, `tenant_validation.rs.md`.

# Integration

```text
authorized organisation lifecycle request and stable references
   ↓
tenants module surface
   ↓
Tenancy registry and Book scope
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible tenants module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [T01](../../TENANCY-ACCEPTANCE-167.md#t01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Proposed isolated interface-manifest fixture for src/tenants expects all 10 direct children. Omit tenant_validation.rs to obtain incomplete interface closure, then restore descriptor; closure alone grants no access or operation and runtime is NotRun.

Original acceptance trace: `rust/crates/platform/tenancy/TENANCY-ACCEPTANCE-167.md#t01`. This is design qualification only; execution and owner acceptance remain NotRun.
