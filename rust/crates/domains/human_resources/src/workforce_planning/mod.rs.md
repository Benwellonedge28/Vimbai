<!-- Src Workforce Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named workforce planning module interfaces, including `planning_horizon.rs`, `recruitment_requirement.rs`, `verification.rs`, `workforce_budget_reference.rs`, `workforce_plan.rs`, `workforce_plan_revision.rs`. The pinned owner design declares `src/workforce_planning/mod.rs` at line 833.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Actuals, scenarios and coverage gaps stay distinct. Delegate estimation, formula and model work to owners. No individualized sensitive inference or automated employment decision. Disclose only reviewed eligible cohort output. Expose these declared child interfaces: `demand/`, `gaps/`, `planning_horizon.rs`, `recruitment_requirement.rs`, `scenarios/`, `supply/`, `verification.rs`, `workforce_budget_reference.rs`, `workforce_plan.rs`, `workforce_plan_revision.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `planning_horizon.rs`, `recruitment_requirement.rs`, `verification.rs`, `workforce_budget_reference.rs`, `workforce_plan.rs`, `workforce_plan_revision.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified aggregate observations and approved forecasts
   ↓
Src Workforce Planning module boundary
   ↓
planning and independent human review
~~~

# Scalability

No semantic limit is imposed on eligible workforce planning module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `IncompletePopulation`, `DisclosureBlocked`, `ModelUnavailable`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `DatasetEdition`, `Scope`, `CohortRef`, `ObservationCutoff`, `ModelEdition`, `OutcomeKind`, `DisclosureStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A forecast calls for 11 filled positions while 9 appointments are qualified. Report 9 observed and 2 projected gap; missing attendance does not mean absence or cause adverse action. In a synthetic composition fixture, import each previously qualified child (`planning_horizon.rs`, `recruitment_requirement.rs`, `verification.rs`, `workforce_budget_reference.rs`, `workforce_plan.rs`, `workforce_plan_revision.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
