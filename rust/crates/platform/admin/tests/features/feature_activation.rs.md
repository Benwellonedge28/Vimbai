# Ownership

This file owns the feature activation verification fixture for Admin `tests/features`. The planned target `tests/features/feature_activation.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 3024.

Exact repository placement verified against [pinned master](../../ADMIN-DESIGN.md) line 3024 for `rust/crates/platform/admin/tests/features/feature_activation.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. Use synthetic authorized feature activation fixtures and verify outcomes, bounds and no unauthorized effects. No probes, exploit reproduction or live target operations.

Reconciliation rule: Feature report fixture distinguishes requested feature edition and observed activation result, without executing a feature transition.

# Integration

```text
approved change manifest and durable per-object outcomes
   ↓
feature activation
   ↓
safe recovery and verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible feature activation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic configuration request names F revision 5; related observation still references F revision 4, so the fixture shows a revision mismatch rather than completion.

Case trace: [a06](../../ADMIN-ACCEPTANCE-174.md#a06).

Apply [A06](../../ADMIN-ACCEPTANCE-174.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
