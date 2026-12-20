<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `attendance_query.rs`, `benefit_enrolment_query.rs`, `employee_search.rs`, `employment_history.rs`, `employment_lookup.rs`, `historical_snapshot_query.rs`, `leave_balance_query.rs`, `leave_history_query.rs`, `pagination.rs`, `performance_query.rs`, `personnel_lookup.rs`, `position_occupancy.rs`, `qualification_query.rs`, `separation_query.rs`, `training_query.rs`, `vacancy_query.rs`, `workforce_availability.rs`, `workforce_lookup.rs`, `working_time_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 3039.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Expose these declared child interfaces: `attendance_query.rs`, `benefit_enrolment_query.rs`, `employee_search.rs`, `employment_history.rs`, `employment_lookup.rs`, `historical_snapshot_query.rs`, `leave_balance_query.rs`, `leave_history_query.rs`, `pagination.rs`, `performance_query.rs`, `personnel_lookup.rs`, `position_occupancy.rs`, `qualification_query.rs`, `separation_query.rs`, `training_query.rs`, `vacancy_query.rs`, `workforce_availability.rs`, `workforce_lookup.rs`, `working_time_query.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `attendance_query.rs`, `benefit_enrolment_query.rs`, `employee_search.rs`, `employment_history.rs`, `employment_lookup.rs`, `historical_snapshot_query.rs`, `leave_balance_query.rs`, `leave_history_query.rs`, `pagination.rs`, `performance_query.rs`, `personnel_lookup.rs`, `position_occupancy.rs`, `qualification_query.rs`, `separation_query.rs`, `training_query.rs`, `vacancy_query.rs`, `workforce_availability.rs`, `workforce_lookup.rs`, `working_time_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped employment operation and qualified source events
   ↓
Src Queries module boundary
   ↓
durable HR record and authorized projection
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit a reviewed time correction then lose the reply. Resolve the original receipt and do not apply again. A revoked offline assignment cannot make previously queued changes official. In a synthetic composition fixture, import each previously qualified child (`attendance_query.rs`, `benefit_enrolment_query.rs`, `employee_search.rs`, `employment_history.rs`, `employment_lookup.rs`, `historical_snapshot_query.rs`, `leave_balance_query.rs`, `leave_history_query.rs`, `pagination.rs`, `performance_query.rs`, `personnel_lookup.rs`, `position_occupancy.rs`, `qualification_query.rs`, `separation_query.rs`, `training_query.rs`, `vacancy_query.rs`, `workforce_availability.rs`, `workforce_lookup.rs`, `working_time_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
