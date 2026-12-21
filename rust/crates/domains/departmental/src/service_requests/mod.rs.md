<!-- Src Service Requests interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_request.rs`, `priority.rs`, `provider_department.rs`, `request_acceptance.rs`, `request_cancellation.rs`, `request_identity.rs`, `request_rejection.rs`, `request_revision.rs`, `requested_completion.rs`, `requested_quantity.rs`, `requesting_department.rs`, `service_reference.rs`, `service_request.rs`, `verification.rs`. The pinned owner design declares `src/service_requests/mod.rs` at line 1469.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `duplicate_request`, `priority`, `provider_department`, `request_acceptance`, `request_cancellation`, `request_identity`, `request_rejection`, `request_revision`, `requested_completion`, `requested_quantity`, `requesting_department`, `service_reference`, `service_request`, `verification`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `duplicate_request.rs`, `priority.rs`, `provider_department.rs`, `request_acceptance.rs`, `request_cancellation.rs`, `request_identity.rs`, `request_rejection.rs`, `request_revision.rs`, `requested_completion.rs`, `requested_quantity.rs`, `requesting_department.rs`, `service_reference.rs`, `service_request.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Beneficiary and capability registry
   ↓
Src Service Requests interface composition
   ↓
Departmental service workflow
~~~

# Scalability

No semantic limit is imposed on valid service requests records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by request revision, owner-established line sequence, stable line ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `request_id`, `revision`, `service_ref`, `quantity`, `unit`, `provider_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Service contract, request and fulfillment (NotRun). Service request Q rev3 has 10 units. Provider delivers 7; beneficiary accepts 6, with 1 under review. Display requested 10, delivered 7, accepted 6, pending review 1, not yet delivered 3 and not yet accepted 4. Only 6 qualify under the approved basis. Exact replay doesn't change totals. Shift the evidence to wrong beneficiary, old service revision or incompatible unit and expect rejection without changed outcomes. For this module, compare closure over `duplicate_request.rs`, `priority.rs`, `provider_department.rs`, `request_acceptance.rs`, `request_cancellation.rs`, `request_identity.rs`, `request_rejection.rs`, `request_revision.rs`, `requested_completion.rs`, `requested_quantity.rs`, `requesting_department.rs`, `service_reference.rs`, `service_request.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
