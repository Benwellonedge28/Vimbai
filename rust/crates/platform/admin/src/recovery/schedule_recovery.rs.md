<!-- Schedule Recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns the schedule recovery contract for Admin `recovery`. The pinned owner design declares `src/recovery/schedule_recovery.rs` at line 2340.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For schedule recovery, carry the same scoped original operation and durable checkpoint. Refuse altered revision, stale authority or unsafe replay, and distinguish timeout from known failure.

# Integration

~~~text
approved change manifest and durable per-object outcomes
   ↓
Schedule Recovery
   ↓
safe recovery and verification
~~~

# Scalability

No semantic limit is imposed on eligible schedule recovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a crash, one durable configuration change is recovered, one pending remains pending; no whole-batch blanket success or duplicate change. At the schedule recovery boundary, verify that for schedule recovery, carry the same scoped original operation and durable checkpoint. Record unfinished coverage separately.
