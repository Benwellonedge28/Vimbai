# Ownership

This file owns the recovery module surface contract for Admin `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2333.

Exact repository placement verified against pinned master line 2333; planned design only, not implementation evidence.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. Expose only the mapped local interfaces: `configuration_recovery.rs`, `execution_reconciliation.rs`, `history_reconciliation.rs`, `incomplete_change.rs`, `interrupted_maintenance.rs`, `interrupted_rollout.rs`, `recovery_context.rs`, `recovery_plan_binding.rs`, `recovery_result.rs`, `schedule_recovery.rs`, `uncertain_execution.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Expose exact recovery-plan and outcome descriptors while retaining unresolved original change references. Direct verified child set: recovery_context.rs, incomplete_change.rs, interrupted_rollout.rs, interrupted_maintenance.rs, uncertain_execution.rs, configuration_recovery.rs, schedule_recovery.rs, history_reconciliation.rs, execution_reconciliation.rs, recovery_plan_binding.rs, recovery_result.rs.

# Integration

```text
approved change manifest and durable per-object outcomes
   ↓
recovery module surface
   ↓
safe recovery and verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Recovery plan describes two changes and one confirmed recovery result; preserve unknown outcome for the other.

Apply [A06](../../ADMIN-ACCEPTANCE-174.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
