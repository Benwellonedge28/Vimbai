# Ownership

This file owns the maintenance / recovery module surface contract for Admin `maintenance/recovery`. The planned target `src/maintenance/recovery/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1591.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 1591; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. Expose only the mapped local interfaces: `interrupted_maintenance.rs`, `reconciliation.rs`, `verification_binding.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Recovery facade records office administrative review interruption, reconciliation reference and independent verification separately, without dispatching maintenance or retry. Direct child contracts: `interrupted_maintenance.rs`, `reconciliation.rs`, `verification_binding.rs`.

# Integration

```text
approved rollout graph and immutable release evidence
   ↓
maintenance / recovery module surface
   ↓
registered deployment owner and independent outcome review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible maintenance / recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock office-document review R interrupted after draft observation, final outcome absent. Display draft historical and R unresolved, no maintenance action.

Apply [A03](../../../ADMIN-ACCEPTANCE-174.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
