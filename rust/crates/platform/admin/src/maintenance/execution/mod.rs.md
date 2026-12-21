# Ownership

This file owns the maintenance / execution module surface contract for Admin `maintenance/execution`. The planned target `src/maintenance/execution/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1582.

Exact owning design pin: [rust/crates/platform/admin/ADMIN-DESIGN.md:1582](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/admin/ADMIN-DESIGN.md#L1582).

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. Expose only the mapped local interfaces: `activation.rs`, `cancellation.rs`, `completion.rs`, `drain_binding.rs`, `progress_binding.rs`, `restriction_binding.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Maintenance execution facade declares local request, drain, restriction and completion observation contracts. Missing matching independent outcome remains incomplete; import performs no maintenance. Direct owner-local child contracts: `activation.rs.md`, `cancellation.rs.md`, `completion.rs.md`, `drain_binding.rs.md`, `progress_binding.rs.md`, `restriction_binding.rs.md`.

# Integration

```text
approved rollout graph and immutable release evidence
   ↓
maintenance / execution module surface
   ↓
registered deployment owner and independent outcome review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible maintenance / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A03](../../../ADMIN-ACCEPTANCE-174.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture maintenance has partial drain report and no completion result. Facade shows incomplete and preserves current status.

Original acceptance trace: `rust/crates/platform/admin/ADMIN-ACCEPTANCE-174.md#a03`. This is design qualification only; execution and owner acceptance remain NotRun.
