<!-- Src Service Catalogue module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named service catalogue module interfaces, including `beneficiary_eligibility.rs`, `catalogue_reference.rs`, `charge_policy_reference.rs`, `internal_service_definition.rs`, `provider_assignment.rs`, `service_classification.rs`, `service_level_reference.rs`, `service_revision.rs`, `service_scope.rs`, `service_unit.rs`, `validation.rs`. The pinned owner design declares `src/service_catalogue/mod.rs` at line 1447.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `beneficiary_eligibility`, `catalogue_reference`, `charge_policy_reference`, `internal_service_definition`, `provider_assignment`, `service_classification`, `service_level_reference`, `service_revision`, `service_scope`, `service_unit`, `validation`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Expose each previously verified child interface only in its declared role: `beneficiary_eligibility.rs`, `catalogue_reference.rs`, `charge_policy_reference.rs`, `internal_service_definition.rs`, `provider_assignment.rs`, `service_classification.rs`, `service_level_reference.rs`, `service_revision.rs`, `service_scope.rs`, `service_unit.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Service provider and Catalogue
   ↓
Src Service Catalogue module boundary
   ↓
Departmental discovery
~~~

# Scalability

No semantic limit is imposed on valid service catalogue records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by request revision, owner-established line sequence, stable line ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `definition_ref`, `service_revision`, `classification`, `unit_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Service contract, request and fulfillment (NotRun). Service request Q rev3 has 10 units. Provider delivers 7; beneficiary accepts 6, with 1 under review. Display requested 10, delivered 7, accepted 6, pending review 1, not yet delivered 3 and not yet accepted 4. Only 6 qualify under the approved basis. Exact replay doesn't change totals. Shift the evidence to wrong beneficiary, old service revision or incompatible unit and expect rejection without changed outcomes. In a synthetic composition fixture, import each previously qualified child (`beneficiary_eligibility.rs`, `catalogue_reference.rs`, `charge_policy_reference.rs`, `internal_service_definition.rs`, `provider_assignment.rs`, `service_classification.rs`, `service_level_reference.rs`, `service_revision.rs`, `service_scope.rs`, `service_unit.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
