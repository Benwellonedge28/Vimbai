# Ownership

This file owns the request repository contract contract for Admin `persistence`. The planned target `src/persistence/request_repository_contract.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2180.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 2180; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For request repository contract, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

Reconciliation rule: Administrative request repository reader preserves original request identity and submitted descriptor edition, even when review references only another request for the same target.

# Integration

```text
approved change manifest and durable per-object outcomes
   ↓
request repository contract
   ↓
safe recovery and verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible request repository contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Q1 and Q2 target F revision 2 and 3; only Q1 has review. Query Q2 returns pending Q2, not Q1 review.

Apply [A06](../../ADMIN-ACCEPTANCE-174.md#a06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
