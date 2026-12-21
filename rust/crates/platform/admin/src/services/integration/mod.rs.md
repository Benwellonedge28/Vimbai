# Ownership

This file owns the services / integration module surface contract for Admin `services/integration`. The planned target `src/services/integration/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1546.

Exact owning design pin: [rust/crates/platform/admin/ADMIN-DESIGN.md:1546](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/admin/ADMIN-DESIGN.md#L1546).

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Catalogue samples and timestamped display rows do not establish live readiness. Quotas are operational, not limits on legitimate accounting data or ownership. Expose only the mapped local interfaces: `configuration_binding.rs`, `health_binding.rs`, `maintenance_binding.rs`, `runtime_binding.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Service integration facade declares references to its named local integration interface types. Importing them neither queries a live service nor modifies service availability. Direct owner-local child contracts: `configuration_binding.rs.md`, `health_binding.rs.md`, `maintenance_binding.rs.md`, `runtime_binding.rs.md`.

# Integration

```text
scoped operational readings and configured allocation policy
   ↓
services / integration module surface
   ↓
operator projection and maintenance review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible services / integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture service descriptor S pairs with an opaque runtime report R, while another service descriptor lacks outcome evidence; view preserves both and second Unknown.

Original acceptance trace: `rust/crates/platform/admin/ADMIN-ACCEPTANCE-174.md#a04`. This is design qualification only; execution and owner acceptance remain NotRun.
