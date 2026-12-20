<!-- Logistics interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped logistics public surface, including consolidation.rs, deconsolidation.rs, logistics_plan.rs, shipment_leg_reference.rs, transfer_point.rs, transport_chain.rs. The pinned owner design declares `src/logistics/mod.rs` at line 1419.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `consolidation.rs`, `coordination`, `deconsolidation.rs`, `delivery`, `intermodal`, `logistics_plan.rs`, `reverse`, `shipment_leg_reference.rs`, `transfer_point.rs`, `transport_chain.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved civilian plans and carriage evidence
   ↓
Logistics interface boundary
   ↓
delivery, claims and return readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by leg occurrence, line and receipt identifier. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for shipment and line, leg ID, quantity/unit, acceptance or rejection and receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Delivery and return receipts. A planned courier attempt plus photo reference and coordinates is not delivery. A verified recipient accepts three of four parcels; route the fourth to a separately documented redelivery attempt and, if accepted by sender on return, mark returned without creating refund or restock. For logistics, use the following isolated fixture assertion: Import the named documented public surface for consolidation.rs, deconsolidation.rs, logistics_plan.rs, shipment_leg_reference.rs, transfer_point.rs, transport_chain.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
