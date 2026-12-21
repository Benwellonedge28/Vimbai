<!-- Src Classifications module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classifications module interfaces, including `absence_classification.rs`, `benefit_classification.rs`, `employment_classification.rs`, `job_classification.rs`, `leave_classification.rs`, `occupation_classification.rs`, `qualification_classification.rs`, `separation_classification.rs`, `skill_classification.rs`, `validation.rs`, `worker_classification.rs`, `workplace_classification.rs`. The pinned owner design declares `src/classifications/mod.rs` at line 545.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `absence_classification.rs`, `benefit_classification.rs`, `employment_classification.rs`, `job_classification.rs`, `leave_classification.rs`, `occupation_classification.rs`, `qualification_classification.rs`, `separation_classification.rs`, `skill_classification.rs`, `validation.rs`, `worker_classification.rs`, `workplace_classification.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `absence_classification.rs`, `benefit_classification.rs`, `employment_classification.rs`, `job_classification.rs`, `leave_classification.rs`, `occupation_classification.rs`, `qualification_classification.rs`, `separation_classification.rs`, `skill_classification.rs`, `validation.rs`, `worker_classification.rs`, `workplace_classification.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified identity and approved workforce records
   ↓
Src Classifications module boundary
   ↓
scoped HR and department consumers
~~~

# Scalability

No semantic limit is imposed on eligible classifications module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history. In a synthetic composition fixture, import each previously qualified child (`absence_classification.rs`, `benefit_classification.rs`, `employment_classification.rs`, `job_classification.rs`, `leave_classification.rs`, `occupation_classification.rs`, `qualification_classification.rs`, `separation_classification.rs`, `skill_classification.rs`, `validation.rs`, `worker_classification.rs`, `workplace_classification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
