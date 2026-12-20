<!-- Src Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `attendance_overview.rs`, `benefits_overview.rs`, `compliance_overview.rs`, `employee_directory.rs`, `employment_overview.rs`, `leave_overview.rs`, `performance_overview.rs`, `position_overview.rs`, `projection_freshness.rs`, `projection_watermark.rs`, `rebuild.rs`, `recruitment_overview.rs`, `roster_overview.rs`, `training_overview.rs`, `workforce_cost_overview.rs`, `workforce_overview.rs`. The pinned owner design declares `src/projections/mod.rs` at line 3069.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Expose these declared child interfaces: `attendance_overview.rs`, `benefits_overview.rs`, `compliance_overview.rs`, `employee_directory.rs`, `employment_overview.rs`, `leave_overview.rs`, `performance_overview.rs`, `position_overview.rs`, `projection_freshness.rs`, `projection_watermark.rs`, `rebuild.rs`, `recruitment_overview.rs`, `roster_overview.rs`, `training_overview.rs`, `workforce_cost_overview.rs`, `workforce_overview.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `attendance_overview.rs`, `benefits_overview.rs`, `compliance_overview.rs`, `employee_directory.rs`, `employment_overview.rs`, `leave_overview.rs`, `performance_overview.rs`, `position_overview.rs`, `projection_freshness.rs`, `projection_watermark.rs`, `rebuild.rs`, `recruitment_overview.rs`, `roster_overview.rs`, `training_overview.rs`, `workforce_cost_overview.rs`, `workforce_overview.rs`. Importing the group dispatches no work.

# Integration

~~~text
original scoped employment operation and qualified source events
   ↓
Src Projections module boundary
   ↓
durable HR record and authorized projection
~~~

# Scalability

No semantic limit is imposed on eligible projections module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `OutcomeUnknown`, `VersionConflict`, `ScopeRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Commit a reviewed time correction then lose the reply. Resolve the original receipt and do not apply again. A revoked offline assignment cannot make previously queued changes official. In a synthetic composition fixture, import each previously qualified child (`attendance_overview.rs`, `benefits_overview.rs`, `compliance_overview.rs`, `employee_directory.rs`, `employment_overview.rs`, `leave_overview.rs`, `performance_overview.rs`, `position_overview.rs`, `projection_freshness.rs`, `projection_watermark.rs`, `rebuild.rs`, `recruitment_overview.rs`, `roster_overview.rs`, `training_overview.rs`, `workforce_cost_overview.rs`, `workforce_overview.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
