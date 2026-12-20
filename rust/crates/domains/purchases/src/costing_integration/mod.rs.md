<!-- Src Costing Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_cost_evidence.rs`, `allocation_driver_evidence.rs`, `cost_centre_reference.rs`, `freight_cost_reference.rs`, `import_cost_reference.rs`, `landed_cost_request.rs`, `project_cost_reference.rs`, `purchase_cost_object.rs`, `purchase_variance_reference.rs`, `reconciliation.rs`, `supplementary_cost_evidence.rs`. The pinned owner design declares `src/costing_integration/mod.rs` at line 1731.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `acquisition_cost_evidence.rs`, `allocation_driver_evidence.rs`, `cost_centre_reference.rs`, `freight_cost_reference.rs`, `import_cost_reference.rs`, `landed_cost_request.rs`, `project_cost_reference.rs`, `purchase_cost_object.rs`, `purchase_variance_reference.rs`, `reconciliation.rs`, `supplementary_cost_evidence.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `acquisition_cost_evidence.rs`, `allocation_driver_evidence.rs`, `cost_centre_reference.rs`, `freight_cost_reference.rs`, `import_cost_reference.rs`, `landed_cost_request.rs`, `project_cost_reference.rs`, `purchase_cost_object.rs`, `purchase_variance_reference.rs`, `reconciliation.rs`, `supplementary_cost_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved charges and Costing receipts
   ↓
Src Costing Integration interface composition
   ↓
cost, variance and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source cost line, object and accepted result edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for exact compatible cost components, allocation and qualified result. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Lot and costs stay linked. Receive 10 measured units, accept 9, hold 1. Match only eligible lots and exact units. An independently accepted USD 5 cost component without refreshed cost aggregate does not prove the total. Supplier serial/lot mismatch blocks conversion even when numbers match. For this module, compare closure over `acquisition_cost_evidence.rs`, `allocation_driver_evidence.rs`, `cost_centre_reference.rs`, `freight_cost_reference.rs`, `import_cost_reference.rs`, `landed_cost_request.rs`, `project_cost_reference.rs`, `purchase_cost_object.rs`, `purchase_variance_reference.rs`, `reconciliation.rs`, `supplementary_cost_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
