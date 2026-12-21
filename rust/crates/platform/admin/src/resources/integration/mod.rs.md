# Ownership

This file owns the resources / integration module surface contract for Admin `resources/integration`. The planned target `src/resources/integration/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1675.

Exact owning design pin: [rust/crates/platform/admin/ADMIN-DESIGN.md:1675](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/admin/ADMIN-DESIGN.md#L1675).

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Catalogue samples and timestamped display rows do not establish live readiness. Quotas are operational, not limits on legitimate accounting data or ownership. Expose only the mapped local interfaces: `entitlement_binding.rs`, `resource_manager_binding.rs`, `runtime_binding.rs`, `security_binding.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Resources integration facade declares runtime and security reference interfaces, with no credential handling, scope decision or service contact through import. Missing current owner evidence remains unavailable. Direct owner-local child contracts: `entitlement_binding.rs.md`, `resource_manager_binding.rs.md`, `runtime_binding.rs.md`, `security_binding.rs.md`.

# Integration

```text
scoped operational readings and configured allocation policy
   ↓
resources / integration module surface
   ↓
operator projection and maintenance review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible resources / integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HealthUnknown`, `PolicyMissing`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_ref`, `health_basis`, `evidence_time`, `budget_edition`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A04](../../../ADMIN-ACCEPTANCE-174.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy resource R has availability observation but current scope result missing. Facade reports unavailable/unresolved, no resource action.

Original acceptance trace: `rust/crates/platform/admin/ADMIN-ACCEPTANCE-174.md#a04`. This is design qualification only; execution and owner acceptance remain NotRun.
