<!-- Src Cost Centres interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_driver_reference.rs`, `controllable_cost_reference.rs`, `cost_centre.rs`, `cost_centre_history.rs`, `cost_centre_identity.rs`, `cost_responsibility_scope.rs`, `costing_reference.rs`, `department_assignment.rs`, `direct_cost_reference.rs`, `indirect_cost_reference.rs`, `reconciliation.rs`, `uncontrollable_cost_reference.rs`. The pinned owner design declares `src/cost_centres/mod.rs` at line 996.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `allocation_driver_reference.rs`, `controllable_cost_reference.rs`, `cost_centre.rs`, `cost_centre_history.rs`, `cost_centre_identity.rs`, `cost_responsibility_scope.rs`, `costing_reference.rs`, `department_assignment.rs`, `direct_cost_reference.rs`, `indirect_cost_reference.rs`, `reconciliation.rs`, `uncontrollable_cost_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Verify the declared composition of these previously qualified child contracts: `allocation_driver_reference.rs`, `controllable_cost_reference.rs`, `cost_centre.rs`, `cost_centre_history.rs`, `cost_centre_identity.rs`, `cost_responsibility_scope.rs`, `costing_reference.rs`, `department_assignment.rs`, `direct_cost_reference.rs`, `indirect_cost_reference.rs`, `reconciliation.rs`, `uncontrollable_cost_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved Costing allocations and authoritative actuals
   ↓
Src Cost Centres interface composition
   ↓
management responsibility and costs readers
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre, period and owner result revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre ID, period, exact currency and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Cost-pool basis and allocation. A qualified USD 90 input uses verified headcount 2 and 1 as a driver. Only accept an independent Costing output matching approved USD 60 and USD 30 basis; legacy equal shares or exclusion/omission cannot qualify solely because total is USD 90. No new journal from an allocation view. For this module, compare closure over `allocation_driver_reference.rs`, `controllable_cost_reference.rs`, `cost_centre.rs`, `cost_centre_history.rs`, `cost_centre_identity.rs`, `cost_responsibility_scope.rs`, `costing_reference.rs`, `department_assignment.rs`, `direct_cost_reference.rs`, `indirect_cost_reference.rs`, `reconciliation.rs`, `uncontrollable_cost_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
