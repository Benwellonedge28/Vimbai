<!-- Src Marketplace interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `buyer_reference.rs`, `commercial_role.rs`, `commission_reference.rs`, `dispute_reference.rs`, `fulfilment_allocation.rs`, `marketplace_order.rs`, `marketplace_reference.rs`, `multi_seller_order.rs`, `reconciliation.rs`, `return_allocation.rs`, `seller_order_allocation.rs`, `seller_reference.rs`, `settlement_reference.rs`. The pinned owner design declares `src/marketplace/mod.rs` at line 1517.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `buyer_reference.rs`, `commercial_role.rs`, `commission_reference.rs`, `dispute_reference.rs`, `fulfilment_allocation.rs`, `marketplace_order.rs`, `marketplace_reference.rs`, `multi_seller_order.rs`, `reconciliation.rs`, `return_allocation.rs`, `seller_order_allocation.rs`, `seller_reference.rs`, `settlement_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `buyer_reference.rs`, `commercial_role.rs`, `commission_reference.rs`, `dispute_reference.rs`, `fulfilment_allocation.rs`, `marketplace_order.rs`, `marketplace_reference.rs`, `multi_seller_order.rs`, `reconciliation.rs`, `return_allocation.rs`, `seller_order_allocation.rs`, `seller_reference.rs`, `settlement_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized marketplace app and separate seller Books
   ↓
Src Marketplace interface composition
   ↓
Sales intake and settlement evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source, seller scope and immutable line identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for marketplace/source ID, seller/Book scope, line quantities and qualified receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Multi-seller order and split delivery. Map ten ordered units to seller A six and B four; A accepts five and B accepts two. Keep seven accepted and three outstanding, sharing no cross-seller customer data; any settled amount requires seller-specific evidence. Wholesale split semantics must not collapse residual units. For this module, compare closure over `buyer_reference.rs`, `commercial_role.rs`, `commission_reference.rs`, `dispute_reference.rs`, `fulfilment_allocation.rs`, `marketplace_order.rs`, `marketplace_reference.rs`, `multi_seller_order.rs`, `reconciliation.rs`, `return_allocation.rs`, `seller_order_allocation.rs`, `seller_reference.rs`, `settlement_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
