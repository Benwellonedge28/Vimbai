<!-- Src Service Agreements interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `agreement_reference.rs`, `beneficiary_reference.rs`, `completion_requirement.rs`, `provider_reference.rs`, `quality_requirement.rs`, `reconciliation.rs`, `response_time_requirement.rs`, `service_breach_reference.rs`, `service_level_evidence.rs`, `service_level_requirement.rs`. The pinned owner design declares `src/service_agreements/mod.rs` at line 1511.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `agreement_reference`, `beneficiary_reference`, `completion_requirement`, `provider_reference`, `quality_requirement`, `reconciliation`, `response_time_requirement`, `service_breach_reference`, `service_level_evidence`, `service_level_requirement`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `agreement_reference.rs`, `beneficiary_reference.rs`, `completion_requirement.rs`, `provider_reference.rs`, `quality_requirement.rs`, `reconciliation.rs`, `response_time_requirement.rs`, `service_breach_reference.rs`, `service_level_evidence.rs`, `service_level_requirement.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Contracts and service owners
   ↓
Src Service Agreements interface composition
   ↓
Departmental service level evaluation
~~~

# Scalability

No semantic limit is imposed on valid service agreements records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by request revision, owner-established line sequence, stable line ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `agreement_ref`, `revision`, `provider_ref`, `beneficiary_ref`, `measurement_basis`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Service contract, request and fulfillment (NotRun). Service request Q rev3 has 10 units. Provider delivers 7; beneficiary accepts 6, with 1 under review. Display requested 10, delivered 7, accepted 6, pending review 1, not yet delivered 3 and not yet accepted 4. Only 6 qualify under the approved basis. Exact replay doesn't change totals. Shift the evidence to wrong beneficiary, old service revision or incompatible unit and expect rejection without changed outcomes. For this module, compare closure over `agreement_reference.rs`, `beneficiary_reference.rs`, `completion_requirement.rs`, `provider_reference.rs`, `quality_requirement.rs`, `reconciliation.rs`, `response_time_requirement.rs`, `service_breach_reference.rs`, `service_level_evidence.rs`, `service_level_requirement.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
