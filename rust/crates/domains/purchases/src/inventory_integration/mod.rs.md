<!-- Src Inventory Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accepted_quantity_evidence.rs`, `goods_in_transit_reference.rs`, `goods_receipt_confirmation.rs`, `goods_receipt_request.rs`, `inventory_adjustment_reference.rs`, `inventory_item_reference.rs`, `lot_reference.rs`, `purchase_return_confirmation.rs`, `purchase_return_request.rs`, `quarantine_reference.rs`, `reconciliation.rs`, `rejected_quantity_evidence.rs`, `serial_reference.rs`. The pinned owner design declares `src/inventory_integration/mod.rs` at line 1666.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `accepted_quantity_evidence.rs`, `goods_in_transit_reference.rs`, `goods_receipt_confirmation.rs`, `goods_receipt_request.rs`, `inventory_adjustment_reference.rs`, `inventory_item_reference.rs`, `lot_reference.rs`, `purchase_return_confirmation.rs`, `purchase_return_request.rs`, `quarantine_reference.rs`, `reconciliation.rs`, `rejected_quantity_evidence.rs`, `serial_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `accepted_quantity_evidence.rs`, `goods_in_transit_reference.rs`, `goods_receipt_confirmation.rs`, `goods_receipt_request.rs`, `inventory_adjustment_reference.rs`, `inventory_item_reference.rs`, `lot_reference.rs`, `purchase_return_confirmation.rs`, `purchase_return_request.rs`, `quarantine_reference.rs`, `reconciliation.rs`, `rejected_quantity_evidence.rs`, `serial_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Inventory receipt and acceptance owners
   ↓
Src Inventory Integration interface composition
   ↓
Purchases and matching readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by line, lot and accepted source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, original line, lot, exact units and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Lot and costs stay linked. Receive 10 measured units, accept 9, hold 1. Match only eligible lots and exact units. An independently accepted USD 5 cost component without refreshed cost aggregate does not prove the total. Supplier serial/lot mismatch blocks conversion even when numbers match. For this module, compare closure over `accepted_quantity_evidence.rs`, `goods_in_transit_reference.rs`, `goods_receipt_confirmation.rs`, `goods_receipt_request.rs`, `inventory_adjustment_reference.rs`, `inventory_item_reference.rs`, `lot_reference.rs`, `purchase_return_confirmation.rs`, `purchase_return_request.rs`, `quarantine_reference.rs`, `reconciliation.rs`, `rejected_quantity_evidence.rs`, `serial_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
