<!-- Exchanges interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped exchanges public surface, including approval_reference.rs, exchange_completion.rs, exchange_request.rs, original_sale_reference.rs, price_difference_reference.rs, reconciliation.rs, replacement_order_reference.rs, return_reference.rs, settlement_adjustment_reference.rs. The pinned owner design declares `src/exchanges/mod.rs` at line 1764.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `approval_reference.rs`, `exchange_completion.rs`, `exchange_request.rs`, `original_sale_reference.rs`, `price_difference_reference.rs`, `reconciliation.rs`, `replacement_order_reference.rs`, `return_reference.rs`, `settlement_adjustment_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized exchange and verified return receipts
   ↓
Exchanges interface boundary
   ↓
replacement and finance evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by exchange ID and original authoritative operation. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original and replacement line IDs, units, price delta and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Returns and exchanges. Receive only one of two authorized return units and reject a second same-line over-return. Keep one returned, one pending, no inferred restock. Replacement order and credit note stay distinct; a credit note does not settle a refund. For exchanges, use the following isolated fixture assertion: Import the named documented public surface for approval_reference.rs, exchange_completion.rs, exchange_request.rs, original_sale_reference.rs, price_difference_reference.rs, reconciliation.rs, replacement_order_reference.rs, return_reference.rs, settlement_adjustment_reference.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
