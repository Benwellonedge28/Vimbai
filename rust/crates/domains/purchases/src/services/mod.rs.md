<!-- Src Services interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `deliverable_reference.rs`, `incomplete_service.rs`, `performance_evidence.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_period.rs`, `service_purchase.rs`, `service_reference.rs`, `service_units.rs`. The pinned owner design declares `src/services/mod.rs` at line 874.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `deliverable_reference.rs`, `incomplete_service.rs`, `performance_evidence.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_period.rs`, `service_purchase.rs`, `service_reference.rs`, `service_units.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `deliverable_reference.rs`, `incomplete_service.rs`, `performance_evidence.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_period.rs`, `service_purchase.rs`, `service_reference.rs`, `service_units.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved obligation and independent provided/accepted facts
   ↓
Src Services interface composition
   ↓
service receipt and billing readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by accepted scope and occurrence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for service scope, qualified units, accepted portion and period. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Recurring service and certified work. Expected work/monthly schedule has three dated portions; only two qualified actuals and one buyer acceptance are present. Show scheduled three, observed two, accepted one. Replaying same calendar occurrence cannot create another acquisition. For this module, compare closure over `deliverable_reference.rs`, `incomplete_service.rs`, `performance_evidence.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_period.rs`, `service_purchase.rs`, `service_reference.rs`, `service_units.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
