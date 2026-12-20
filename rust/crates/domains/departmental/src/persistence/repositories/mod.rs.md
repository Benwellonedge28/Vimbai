<!-- Src Persistence Repositories interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_driver_evidence.rs`, `department_revisions.rs`, `departments.rs`, `hierarchy_relationships.rs`, `internal_operations.rs`, `internal_services.rs`, `management_assignments.rs`, `memberships.rs`, `reconciliation.rs`, `resource_assignments.rs`, `responsibility_centres.rs`, `restructuring_operations.rs`, `service_requests.rs`. The pinned owner design declares `src/persistence/repositories/mod.rs` at line 2747.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `allocation_driver_evidence`, `department_revisions`, `departments`, `hierarchy_relationships`, `internal_operations`, `internal_services`, `management_assignments`, `memberships`, `reconciliation`, `resource_assignments`, `responsibility_centres`, `restructuring_operations`, `service_requests`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `allocation_driver_evidence.rs`, `department_revisions.rs`, `departments.rs`, `hierarchy_relationships.rs`, `internal_operations.rs`, `internal_services.rs`, `management_assignments.rs`, `memberships.rs`, `reconciliation.rs`, `resource_assignments.rs`, `responsibility_centres.rs`, `restructuring_operations.rs`, `service_requests.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Departmental state transitions
   ↓
Src Persistence Repositories interface composition
   ↓
Departmental query and recovery ports
~~~

# Scalability

No semantic limit is imposed on valid persistence/repositories records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by aggregate revision or owner commit sequence, then operation ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `record_id`, `scope`, `revision`, `valid_interval`, `source_refs`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Durable recovery and migration (NotRun). Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot. For this module, compare closure over `allocation_driver_evidence.rs`, `department_revisions.rs`, `departments.rs`, `hierarchy_relationships.rs`, `internal_operations.rs`, `internal_services.rs`, `management_assignments.rs`, `memberships.rs`, `reconciliation.rs`, `resource_assignments.rs`, `responsibility_centres.rs`, `restructuring_operations.rs`, `service_requests.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
