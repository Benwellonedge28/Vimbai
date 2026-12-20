<!-- Src Departmental Economics Service Economics composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src departmental economics service economics module surface and declared child composition, including `service_capacity_reference.rs`, `service_demand_reference.rs`, `unit_service_cost_reference.rs`. The pinned owner design declares `src/departmental_economics/service_economics/mod.rs` at line 2169.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `service_capacity_reference`, `service_demand_reference`, `unit_service_cost_reference`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep the previously verified interfaces `service_capacity_reference.rs`, `service_demand_reference.rs`, `unit_service_cost_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Service delivery and cost owners
   ↓
Src Departmental Economics Service Economics composition boundary
   ↓
Departmental service planning
~~~

# Scalability

No semantic limit is imposed on valid departmental economics/service economics records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by comparison period, scenario or benchmark vintage, stable input ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `service_ref`, `period`, `accepted_volume`, `unit`, `cost_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Scenario and benchmark reproducibility (NotRun). For planned scenarios with 6 accepted service units and USD15.00 eligible exact costs, qualified unit cost is USD2.50; zero units yields an undefined unit cost. A comparison with different output coverage remains incomparable unless an approved normalization is applied. Replaying frozen inputs reproduces results regardless of arrival order. Scenario approval alone cannot enact closure or outsourcing. Exercise the composition with the verified neighboring interfaces `service_capacity_reference.rs`, `service_demand_reference.rs`, `unit_service_cost_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
