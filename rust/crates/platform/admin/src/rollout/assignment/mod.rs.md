# Ownership

This file owns the rollout / assignment module surface contract for Admin `rollout/assignment`. The planned target `src/rollout/assignment/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1407.

Exact planned location: [pinned master](../../../ADMIN-DESIGN.md) line 1407; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. Expose only the mapped local interfaces: `assignment_context.rs`, `assignment_key.rs`, `assignment_result.rs`, `deterministic_assignment.rs`, `eligibility.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Historical rollout-assignment records preserve assignment request, scope, edition and supplied observed result separately from actual release application. Exact direct child contracts: `assignment_context.rs`, `assignment_key.rs`, `assignment_result.rs`, `deterministic_assignment.rs`, `eligibility.rs`.

# Integration

```text
approved rollout graph and immutable release evidence
   ↓
rollout / assignment module surface
   ↓
registered deployment owner and independent outcome review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible rollout / assignment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic group has recorded proposed assignment A1 with no rollout result; retain pending result and no active release inference.

Apply [A03](../../../ADMIN-ACCEPTANCE-174.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
