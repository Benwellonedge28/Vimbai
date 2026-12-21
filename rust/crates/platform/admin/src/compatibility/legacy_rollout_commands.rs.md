# Ownership

This file owns the legacy rollout commands contract for Admin `compatibility`. The planned target `src/compatibility/legacy_rollout_commands.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2719.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 2719; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For legacy rollout commands, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

Reconciliation rule: Compatibility representation keeps historical rollout request and its recorded result as immutable administrative metadata; it cannot re-invoke the legacy operation.

# Integration

```text
approved change manifest and durable per-object outcomes
   ↓
legacy rollout commands
   ↓
safe recovery and verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible legacy rollout commands work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock historical rollout R requested June 2 but result missing. Display archived request and unresolved result without replay, current descriptor unchanged.

Apply [A06](../../ADMIN-ACCEPTANCE-174.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
