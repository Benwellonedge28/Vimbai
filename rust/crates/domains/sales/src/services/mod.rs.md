<!-- Src Services interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `appointment_reference.rs`, `fixed_price_service.rs`, `milestone_service.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_capacity_reference.rs`, `service_completion.rs`, `service_order.rs`, `service_sale.rs`, `service_schedule.rs`, `service_scope.rs`, `service_unit.rs`, `time_based_service.rs`, `usage_based_service.rs`. The pinned owner design declares `src/services/mod.rs` at line 1375.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `appointment_reference.rs`, `fixed_price_service.rs`, `milestone_service.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_capacity_reference.rs`, `service_completion.rs`, `service_order.rs`, `service_sale.rs`, `service_schedule.rs`, `service_scope.rs`, `service_unit.rs`, `time_based_service.rs`, `usage_based_service.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `appointment_reference.rs`, `fixed_price_service.rs`, `milestone_service.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_capacity_reference.rs`, `service_completion.rs`, `service_order.rs`, `service_sale.rs`, `service_schedule.rs`, `service_scope.rs`, `service_unit.rs`, `time_based_service.rs`, `usage_based_service.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified work facts and accepted terms
   ↓
Src Services interface composition
   ↓
Sales order, fulfilment and billing proposals
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by service occurrence and receipt revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for service scope ID, typed unit, occurrence and performance/acceptance state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Project and warranty evidence. Deliver ten milestone units and obtain approval for eight; send billing input for eight only under qualified terms. A later warranty request for one unit is not authorized repair, replacement, credit or refund. A case closure doesn't settle it. For this module, compare closure over `appointment_reference.rs`, `fixed_price_service.rs`, `milestone_service.rs`, `reconciliation.rs`, `service_acceptance.rs`, `service_capacity_reference.rs`, `service_completion.rs`, `service_order.rs`, `service_sale.rs`, `service_schedule.rs`, `service_scope.rs`, `service_unit.rs`, `time_based_service.rs`, `usage_based_service.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
