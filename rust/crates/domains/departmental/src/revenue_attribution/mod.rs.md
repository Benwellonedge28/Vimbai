<!-- Src Revenue Attribution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `attribution_correction_request.rs`, `attribution_policy_reference.rs`, `attribution_requirement.rs`, `attribution_result_reference.rs`, `beneficiary_department.rs`, `contributing_department.rs`, `originating_department.rs`, `recognised_revenue_reference.rs`, `reconciliation.rs`, `shared_revenue_requirement.rs`. The pinned owner design declares `src/revenue_attribution/mod.rs` at line 1890.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `attribution_correction_request`, `attribution_policy_reference`, `attribution_requirement`, `attribution_result_reference`, `beneficiary_department`, `contributing_department`, `originating_department`, `recognised_revenue_reference`, `reconciliation`, `shared_revenue_requirement`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `attribution_correction_request.rs`, `attribution_policy_reference.rs`, `attribution_requirement.rs`, `attribution_result_reference.rs`, `beneficiary_department.rs`, `contributing_department.rs`, `originating_department.rs`, `recognised_revenue_reference.rs`, `reconciliation.rs`, `shared_revenue_requirement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting facts and responsibility policy
   ↓
Src Revenue Attribution interface composition
   ↓
Departmental revenue view
~~~

# Scalability

No semantic limit is imposed on valid revenue attribution records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by measure/fact revision, period, scoped stable ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `recognition_ref`, `attribution_revision`, `department_ref`, `exact_share`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Financial attribution and shared performance (NotRun). Given USD100.00 of recognized revenue, eligible attribution shares 60:40 reconstruct exactly USD100.00 without a second journal. Changing one input to ZiG or deleting the owner receipt disqualifies the result even when printed digits agree. A provider reports 9/10 service success without accepted coverage; a scorecard cannot count it as full achieved performance. A zero or missing denominator produces different explicitly qualified states. For this module, compare closure over `attribution_correction_request.rs`, `attribution_policy_reference.rs`, `attribution_requirement.rs`, `attribution_result_reference.rs`, `beneficiary_department.rs`, `contributing_department.rs`, `originating_department.rs`, `recognised_revenue_reference.rs`, `reconciliation.rs`, `shared_revenue_requirement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
