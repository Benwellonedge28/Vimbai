# Ownership

This file owns the activation contract for Admin `maintenance/execution`. The planned target `src/maintenance/execution/activation.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1583.

Exact owning design pin: [rust/crates/platform/admin/ADMIN-DESIGN.md:1583](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/admin/ADMIN-DESIGN.md#L1583).

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. For activation, bind the maintenance / execution interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

**File-specific invariant:** Maintenance activation request must have independently qualified matching current operation and scope before being treated active. Missing result leaves proposed work pending.

# Integration

```text
approved rollout graph and immutable release evidence
   ↓
activation
   ↓
registered deployment owner and independent outcome review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible activation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture maintenance request M2 has only prior M1 review and no current activation outcome. Return blocked, no maintenance action.

Original acceptance trace: `rust/crates/platform/admin/ADMIN-ACCEPTANCE-174.md#a03`. This is design qualification only; execution and owner acceptance remain NotRun.
