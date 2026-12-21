<!-- Delivery interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped delivery public surface, including customer_collection.rs, delivery_confirmation.rs, delivery_exception.rs, delivery_reference.rs, delivery_requirement.rs, delivery_schedule.rs, direct_delivery.rs, partial_delivery.rs, proof_of_delivery_reference.rs, reconciliation.rs. The pinned owner design declares `src/delivery/mod.rs` at line 1659.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `customer_collection.rs`, `delivery_confirmation.rs`, `delivery_exception.rs`, `delivery_reference.rs`, `delivery_requirement.rs`, `delivery_schedule.rs`, `direct_delivery.rs`, `partial_delivery.rs`, `proof_of_delivery_reference.rs`, `reconciliation.rs`, `shipment_reference.rs`, `transport_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified Logistics, Transport or customer evidence
   ↓
Delivery interface boundary
   ↓
fulfilment and invoice preparation
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by line and qualified occurrence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for order/line, exact units, occurrence, accepted delivery or refusal. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Shipment, delivery and acceptance. Order ten units; owner proves eight dispatched, seven delivered, six accepted and one refused. Show six accepted and four remaining unless independently released; shipment is not delivery or acceptance. Replaying receipt does not increase any count. For delivery, use the following isolated fixture assertion: Import the named documented public surface for customer_collection.rs, delivery_confirmation.rs, delivery_exception.rs, delivery_reference.rs, delivery_requirement.rs, delivery_schedule.rs, direct_delivery.rs, partial_delivery.rs, proof_of_delivery_reference.rs, reconciliation.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
