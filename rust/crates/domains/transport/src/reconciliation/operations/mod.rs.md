<!-- Src Reconciliation Operations module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named operations module interfaces, including `baggage_reconciliation.rs`, `freight_delivery.rs`, `fuel_consumption.rs`, `passenger_count.rs`, `planned_vs_actual_distance.rs`, `scheduled_vs_completed.rs`, `ticket_redemption.rs`. The pinned owner design declares `src/reconciliation/operations/mod.rs` at line 2225.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `baggage_reconciliation.rs`, `freight_delivery.rs`, `fuel_consumption.rs`, `passenger_count.rs`, `planned_vs_actual_distance.rs`, `scheduled_vs_completed.rs`, `ticket_redemption.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `baggage_reconciliation.rs`, `freight_delivery.rs`, `fuel_consumption.rs`, `passenger_count.rs`, `planned_vs_actual_distance.rs`, `scheduled_vs_completed.rs`, `ticket_redemption.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified financial and operational evidence sources
   ↓
Src Reconciliation Operations module boundary
   ↓
scoped review and successor receipts
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, period and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for line identity, original source IDs, exact units and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Funds and operations remain independent. A USD 20 expected fare has USD 12 independently evidenced cash collection, USD 8 remittance evidence, and no posting. Preserve unpaid/unknown basis by responsible authority, report USD 4 collection-remittance gap at that cutoff, and do not report USD 20 or USD 8 posted. In a synthetic composition fixture, import each previously qualified child (`baggage_reconciliation.rs`, `freight_delivery.rs`, `fuel_consumption.rs`, `passenger_count.rs`, `planned_vs_actual_distance.rs`, `scheduled_vs_completed.rs`, `ticket_redemption.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
