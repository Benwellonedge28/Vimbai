<!-- Src Workforce interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `competence_reference.rs`, `full_time_equivalent_evidence.rs`, `headcount_evidence.rs`, `personnel_reference.rs`, `position_reference.rs`, `reconciliation.rs`, `staffing_capacity.rs`, `staffing_requirement.rs`, `vacancy_reference.rs`, `workforce_assignment.rs`, `workforce_cost_reference.rs`, `workforce_distribution.rs`, `workforce_transfer.rs`, `working_time_reference.rs`. The pinned owner design declares `src/workforce/mod.rs` at line 895.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `competence_reference`, `full_time_equivalent_evidence`, `headcount_evidence`, `personnel_reference`, `position_reference`, `reconciliation`, `staffing_capacity`, `staffing_requirement`, `vacancy_reference`, `workforce_assignment`, `workforce_cost_reference`, `workforce_distribution`, `workforce_transfer`, `working_time_reference`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `competence_reference.rs`, `full_time_equivalent_evidence.rs`, `headcount_evidence.rs`, `personnel_reference.rs`, `position_reference.rs`, `reconciliation.rs`, `staffing_capacity.rs`, `staffing_requirement.rs`, `vacancy_reference.rs`, `workforce_assignment.rs`, `workforce_cost_reference.rs`, `workforce_distribution.rs`, `workforce_transfer.rs`, `working_time_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
HR and work-time facts
   ↓
Src Workforce interface composition
   ↓
Departmental staffing planner
~~~

# Scalability

No semantic limit is imposed on valid workforce records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by period start, owner version, stable record ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `person_ref`, `position_ref`, `valid_interval`, `accepted_hours`, `capacity_revision`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Planning, committee and workforce (NotRun). Two departmental assignments for HR person P overlap 10:00–12:00; a 1.0 verified available unit cannot cover shares 0.6 and 0.5. At the former manager term end, a successor proposal without active appointment cannot approve. With 18 approved hours and a documented 36-hour schedule, qualified FTE is 0.5; withholding the schedule yields EvidenceMissing, not 1.0. Re-run at pinned revisions without altering earlier reports. Proposed test: active approved plan cannot be activated with a now-invalid dependency. For this module, compare closure over `competence_reference.rs`, `full_time_equivalent_evidence.rs`, `headcount_evidence.rs`, `personnel_reference.rs`, `position_reference.rs`, `reconciliation.rs`, `staffing_capacity.rs`, `staffing_requirement.rs`, `vacancy_reference.rs`, `workforce_assignment.rs`, `workforce_cost_reference.rs`, `workforce_distribution.rs`, `workforce_transfer.rs`, `working_time_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
