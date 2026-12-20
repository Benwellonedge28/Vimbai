<!-- Src Facilities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `departmental_space_assignment.rs`, `facility_maintenance_reference.rs`, `facility_reference.rs`, `facility_service_requirement.rs`, `facility_usage_evidence.rs`, `floor_area_evidence.rs`, `reconciliation.rs`, `shared_space_assignment.rs`, `utility_consumption_reference.rs`. The pinned owner design declares `src/facilities/mod.rs` at line 1391.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `departmental_space_assignment`, `facility_maintenance_reference`, `facility_reference`, `facility_service_requirement`, `facility_usage_evidence`, `floor_area_evidence`, `reconciliation`, `shared_space_assignment`, `utility_consumption_reference`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `departmental_space_assignment.rs`, `facility_maintenance_reference.rs`, `facility_reference.rs`, `facility_service_requirement.rs`, `facility_usage_evidence.rs`, `floor_area_evidence.rs`, `reconciliation.rs`, `shared_space_assignment.rs`, `utility_consumption_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Facilities and utility sources
   ↓
Src Facilities interface composition
   ↓
Departmental space register
~~~

# Scalability

No semantic limit is imposed on valid facilities records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by resource identity, effective interval start, owner receipt ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `space_ref`, `occupancy_interval`, `dimension`, `reading_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Resource conservation and destination receipts (NotRun). A department requests ten stock units. Inventory confirms seven dispatched and six accepted by destination; visible states are seven dispatched, six accepted, one unresolved in transit, three not dispatched. A simultaneous attempt to exclusively reassign the in-transit resources must not commit. Asset and Facilities assignments never create ledger, disposal or maintenance clearance. On timeout, reconcile using the original request before retry. For this module, compare closure over `departmental_space_assignment.rs`, `facility_maintenance_reference.rs`, `facility_reference.rs`, `facility_service_requirement.rs`, `facility_usage_evidence.rs`, `floor_area_evidence.rs`, `reconciliation.rs`, `shared_space_assignment.rs`, `utility_consumption_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
