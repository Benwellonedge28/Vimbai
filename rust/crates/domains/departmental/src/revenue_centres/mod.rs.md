<!-- Src Revenue Centres interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `department_assignment.rs`, `recognised_revenue_reference.rs`, `reconciliation.rs`, `revenue_attribution_policy.rs`, `revenue_centre.rs`, `revenue_centre_history.rs`, `revenue_centre_identity.rs`, `revenue_responsibility_scope.rs`, `revenue_target_reference.rs`, `sales_reference.rs`. The pinned owner design declares `src/revenue_centres/mod.rs` at line 1021.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `department_assignment.rs`, `recognised_revenue_reference.rs`, `reconciliation.rs`, `revenue_attribution_policy.rs`, `revenue_centre.rs`, `revenue_centre_history.rs`, `revenue_centre_identity.rs`, `revenue_responsibility_scope.rs`, `revenue_target_reference.rs`, `sales_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Verify the declared composition of these previously qualified child contracts: `department_assignment.rs`, `recognised_revenue_reference.rs`, `reconciliation.rs`, `revenue_attribution_policy.rs`, `revenue_centre.rs`, `revenue_centre_history.rs`, `revenue_centre_identity.rs`, `revenue_responsibility_scope.rs`, `revenue_target_reference.rs`, `sales_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Sales and Accounting revenue evidence
   ↓
Src Revenue Centres interface composition
   ↓
revenue responsibility reporting
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre and qualified amount revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre, exact currency/period and independent recognised/posting refs. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Responsibility-centre evidence. A department assigned to service and profit centres has approved service for seven units and qualified recognized revenue USD 50 but no posted receipt. Show separate views without doubling revenue, no settlement or recognition inferred from internal billing approval. For this module, compare closure over `department_assignment.rs`, `recognised_revenue_reference.rs`, `reconciliation.rs`, `revenue_attribution_policy.rs`, `revenue_centre.rs`, `revenue_centre_history.rs`, `revenue_centre_identity.rs`, `revenue_responsibility_scope.rs`, `revenue_target_reference.rs`, `sales_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
