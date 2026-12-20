<!-- Src Shared Services interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_requirement.rs`, `beneficiary_registry.rs`, `provider_assignment.rs`, `reconciliation.rs`, `service_consumption_evidence.rs`, `service_cost_pool_reference.rs`, `service_performance.rs`, `service_usage_driver.rs`, `shared_capacity.rs`, `shared_service_definition.rs`. The pinned owner design declares `src/shared_services/mod.rs` at line 1532.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `allocation_requirement`, `beneficiary_registry`, `provider_assignment`, `reconciliation`, `service_consumption_evidence`, `service_cost_pool_reference`, `service_performance`, `service_usage_driver`, `shared_capacity`, `shared_service_definition`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Verify the declared composition of these previously qualified child contracts: `allocation_requirement.rs`, `beneficiary_registry.rs`, `provider_assignment.rs`, `reconciliation.rs`, `service_consumption_evidence.rs`, `service_cost_pool_reference.rs`, `service_performance.rs`, `service_usage_driver.rs`, `shared_capacity.rs`, `shared_service_definition.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Beneficiary registry and accepted service usage
   ↓
Src Shared Services interface composition
   ↓
Costing and shared capacity coordinator
~~~

# Scalability

No semantic limit is imposed on valid shared services records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by Book, currency, applicable period, financial source identity. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `service_ref`, `beneficiary_ref`, `period`, `usage`, `unit`, `cost_pool_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Charging, costing and finance (NotRun). At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete. For this module, compare closure over `allocation_requirement.rs`, `beneficiary_registry.rs`, `provider_assignment.rs`, `reconciliation.rs`, `service_consumption_evidence.rs`, `service_cost_pool_reference.rs`, `service_performance.rs`, `service_usage_driver.rs`, `shared_capacity.rs`, `shared_service_definition.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
