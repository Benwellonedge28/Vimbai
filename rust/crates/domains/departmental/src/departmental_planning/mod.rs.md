<!-- Src Departmental Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named departmental planning module interfaces, including `budget_plan_reference.rs`, `departmental_plan.rs`, `dependency_plan.rs`, `operational_plan.rs`, `plan_activation.rs`, `plan_approval.rs`, `plan_review.rs`, `plan_revision.rs`, `planning_context.rs`, `planning_horizon.rs`, `resource_plan_reference.rs`, `service_plan.rs`, `strategic_plan_reference.rs`, `workforce_plan_reference.rs`. The pinned owner design declares `src/departmental_planning/mod.rs` at line 1224.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `budget_plan_reference`, `departmental_plan`, `dependency_plan`, `operational_plan`, `plan_activation`, `plan_approval`, `plan_review`, `plan_revision`, `planning_context`, `planning_horizon`, `resource_plan_reference`, `service_plan`, `strategic_plan_reference`, `verification`, `workforce_plan_reference`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Expose each previously verified child interface only in its declared role: `budget_plan_reference.rs`, `departmental_plan.rs`, `dependency_plan.rs`, `operational_plan.rs`, `plan_activation.rs`, `plan_approval.rs`, `plan_review.rs`, `plan_revision.rs`, `planning_context.rs`, `planning_horizon.rs`, `resource_plan_reference.rs`, `service_plan.rs`, `strategic_plan_reference.rs`, `workforce_plan_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
Approved objectives and dependencies
   ↓
Src Departmental Planning module boundary
   ↓
Departmental plan activation
~~~

# Scalability

No semantic limit is imposed on valid departmental planning records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by period start, owner version, stable record ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `plan_id`, `revision`, `horizon`, `input_versions`, `approval_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Planning, committee and workforce (NotRun). Two departmental assignments for HR person P overlap 10:00–12:00; a 1.0 verified available unit cannot cover shares 0.6 and 0.5. At the former manager term end, a successor proposal without active appointment cannot approve. With 18 approved hours and a documented 36-hour schedule, qualified FTE is 0.5; withholding the schedule yields EvidenceMissing, not 1.0. Re-run at pinned revisions without altering earlier reports. Proposed test: active approved plan cannot be activated with a now-invalid dependency. In a synthetic composition fixture, import each previously qualified child (`budget_plan_reference.rs`, `departmental_plan.rs`, `dependency_plan.rs`, `operational_plan.rs`, `plan_activation.rs`, `plan_approval.rs`, `plan_review.rs`, `plan_revision.rs`, `planning_context.rs`, `planning_horizon.rs`, `resource_plan_reference.rs`, `service_plan.rs`, `strategic_plan_reference.rs`, `workforce_plan_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
