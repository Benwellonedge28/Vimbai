<!-- Fulfilment; planned design only, no implementation claimed. -->

# Ownership

This file owns the fulfilment module public surface, including backorder.rs, completion.rs, consolidated_fulfilment.rs, delay.rs, dispatch_reference.rs, drop_shipment.rs, failed_fulfilment.rs, fulfilment.rs. The pinned owner design declares `src/fulfilment/mod.rs` at line 1628.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `backorder.rs`, `completion.rs`, `consolidated_fulfilment.rs`, `delay.rs`, `dispatch_reference.rs`, `drop_shipment.rs`, `failed_fulfilment.rs`, `fulfilment.rs`, `fulfilment_line.rs`, `fulfilment_request.rs`, `fulfilment_schedule.rs`, `outstanding_quantity.rs`, `packing_reference.rs`, `partial_fulfilment.rs`, `picking_reference.rs`, `production_reference.rs`, `reservation_reference.rs`, `service_execution_reference.rs`, `split_fulfilment.rs`, `substitution.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved order and qualified Inventory/Logistics evidence
   ↓
Fulfilment
   ↓
delivery and Sales projection
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by line, owner kind and accepted receipt. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for line ID, approval/owner receipt kind, unit and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Shipment, delivery and acceptance. Order ten units; owner proves eight dispatched, seven delivered, six accepted and one refused. Show six accepted and four remaining unless independently released; shipment is not delivery or acceptance. Replaying receipt does not increase any count. For fulfilment, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for backorder.rs, completion.rs, consolidated_fulfilment.rs, delay.rs, dispatch_reference.rs, drop_shipment.rs, failed_fulfilment.rs, fulfilment.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
