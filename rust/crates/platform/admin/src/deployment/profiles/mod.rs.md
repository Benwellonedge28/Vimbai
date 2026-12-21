# Ownership

This file owns the deployment / profiles module surface contract for Admin `deployment/profiles`. The planned target `src/deployment/profiles/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 741.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 741; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. Expose only the mapped local interfaces: `deployment_profile.rs`, `federated_profile.rs`, `local_profile.rs`, `managed_profile.rs`, `offline_profile.rs`, `profile_registry.rs`, `self_hosted_profile.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Profile metadata facade retains declared hosting modes and registered descriptor revisions separately from observed availability and does not change deployment configuration. Direct child contracts: `deployment_profile.rs`, `federated_profile.rs`, `local_profile.rs`, `managed_profile.rs`, `offline_profile.rs`, `profile_registry.rs`, `self_hosted_profile.rs`.

# Integration

```text
approved rollout graph and immutable release evidence
   ↓
deployment / profiles module surface
   ↓
registered deployment owner and independent outcome review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible deployment / profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock local P1 registered and managed P2 registered with unavailable observation; report both declared modes and independent status without launching a deployment.

Apply [A03](../../../ADMIN-ACCEPTANCE-174.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
