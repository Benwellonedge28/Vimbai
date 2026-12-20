<!-- Legacy Rollout Schedule; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy rollout schedule contract for Admin `migration`. The pinned owner design declares `src/migration/legacy_rollout_schedule.rs` at line 2697.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For legacy rollout schedule, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

# Integration

~~~text
approved change manifest and durable per-object outcomes
   ↓
Legacy Rollout Schedule
   ↓
safe recovery and verification
~~~

# Scalability

No semantic limit is imposed on eligible legacy rollout schedule work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a crash, one durable configuration change is recovered, one pending remains pending; no whole-batch blanket success or duplicate change. At the legacy rollout schedule boundary, verify that for legacy rollout schedule, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Record unfinished coverage separately.
