<!-- Src Service Delivery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `corrective_requirement.rs`, `delivered_quantity.rs`, `delivery_completion.rs`, `delivery_evidence.rs`, `delivery_reference.rs`, `delivery_scope.rs`, `execution_reference.rs`, `partial_delivery.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_dispute.rs`, `service_rejection.rs`. The pinned owner design declares `src/service_delivery/mod.rs` at line 1490.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `corrective_requirement`, `delivered_quantity`, `delivery_completion`, `delivery_evidence`, `delivery_reference`, `delivery_scope`, `execution_reference`, `partial_delivery`, `reconciliation`, `service_acceptance`, `service_dispute`, `service_rejection`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `corrective_requirement.rs`, `delivered_quantity.rs`, `delivery_completion.rs`, `delivery_evidence.rs`, `delivery_reference.rs`, `delivery_scope.rs`, `execution_reference.rs`, `partial_delivery.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_dispute.rs`, `service_rejection.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Provider execution and beneficiary decision
   ↓
Src Service Delivery interface composition
   ↓
Departmental fulfillment register
~~~

# Scalability

No semantic limit is imposed on valid service delivery records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by request revision, owner-established line sequence, stable line ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `delivery_id`, `request_revision`, `delivered`, `accepted`, `unit`, `evidence_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Service contract, request and fulfillment (NotRun). Service request Q rev3 has 10 units. Provider delivers 7; beneficiary accepts 6, with 1 under review. Display requested 10, delivered 7, accepted 6, pending review 1, not yet delivered 3 and not yet accepted 4. Only 6 qualify under the approved basis. Exact replay doesn't change totals. Shift the evidence to wrong beneficiary, old service revision or incompatible unit and expect rejection without changed outcomes. For this module, compare closure over `corrective_requirement.rs`, `delivered_quantity.rs`, `delivery_completion.rs`, `delivery_evidence.rs`, `delivery_reference.rs`, `delivery_scope.rs`, `execution_reference.rs`, `partial_delivery.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_dispute.rs`, `service_rejection.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
