<!-- Src Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named profiles module interfaces, including `applicability.rs`, `profile_definition.rs`, `profile_registry.rs`, `validation.rs`. The pinned owner design declares `src/profiles/mod.rs` at line 568.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Expose these declared child interfaces: `applicability.rs`, `enterprise/`, `household_employer/`, `multinational/`, `nonprofit/`, `profile_definition.rs`, `profile_registry.rs`, `public_sector/`, `small_employer/`, `validation.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `applicability.rs`, `profile_definition.rs`, `profile_registry.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified identity and approved workforce records
   ↓
Src Profiles module boundary
   ↓
scoped HR and department consumers
~~~

# Scalability

No semantic limit is imposed on eligible profiles module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `AmbiguousWorker`, `AssignmentConflict`, `AuthorityMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history. In a synthetic composition fixture, import each previously qualified child (`applicability.rs`, `profile_definition.rs`, `profile_registry.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
