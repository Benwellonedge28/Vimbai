<!-- Src Profit Centres interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocated_overhead_reference.rs`, `contribution_reference.rs`, `controllable_profit_reference.rs`, `cost_responsibility.rs`, `department_assignment.rs`, `operating_profit_reference.rs`, `profit_centre.rs`, `profit_centre_identity.rs`, `profit_target_reference.rs`, `reconciliation.rs`, `revenue_responsibility.rs`. The pinned owner design declares `src/profit_centres/mod.rs` at line 1042.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `allocated_overhead_reference.rs`, `contribution_reference.rs`, `controllable_profit_reference.rs`, `cost_responsibility.rs`, `department_assignment.rs`, `operating_profit_reference.rs`, `profit_centre.rs`, `profit_centre_identity.rs`, `profit_target_reference.rs`, `reconciliation.rs`, `revenue_responsibility.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Verify the declared composition of these previously qualified child contracts: `allocated_overhead_reference.rs`, `contribution_reference.rs`, `controllable_profit_reference.rs`, `cost_responsibility.rs`, `department_assignment.rs`, `operating_profit_reference.rs`, `profit_centre.rs`, `profit_centre_identity.rs`, `profit_target_reference.rs`, `reconciliation.rs`, `revenue_responsibility.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved cost, revenue and management evidence
   ↓
Src Profit Centres interface composition
   ↓
profit responsibility views
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre and qualified comparison edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre, basis period, exact amounts and policy version. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Responsibility-centre evidence. A department assigned to service and profit centres has approved service for seven units and qualified recognized revenue USD 50 but no posted receipt. Show separate views without doubling revenue, no settlement or recognition inferred from internal billing approval. For this module, compare closure over `allocated_overhead_reference.rs`, `contribution_reference.rs`, `controllable_profit_reference.rs`, `cost_responsibility.rs`, `department_assignment.rs`, `operating_profit_reference.rs`, `profit_centre.rs`, `profit_centre_identity.rs`, `profit_target_reference.rs`, `reconciliation.rs`, `revenue_responsibility.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
