<!-- Amendments; planned design only, no implementation claimed. -->

# Ownership

This file owns the amendments module public surface, including amendment_reason.rs, amendment_request.rs, approval_invalidation.rs, change_order.rs, commercial_term_change.rs, completion.rs, customer_change.rs, delivery_change.rs. The pinned owner design declares `src/amendments/mod.rs` at line 1700.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `amendment_reason.rs`, `amendment_request.rs`, `approval_invalidation.rs`, `change_order.rs`, `commercial_term_change.rs`, `completion.rs`, `customer_change.rs`, `delivery_change.rs`, `financial_adjustment_reference.rs`, `price_change.rs`, `quantity_change.rs`, `reservation_adjustment_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized amendments and owner approvals
   ↓
Amendments
   ↓
order revision writer
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original operation, accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for base revision, amendment ID, changed scope and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Stale approval. Approve an order at quantity four with frozen revision. Change quantity to five then attempt application with original approval; reject without updates. Fresh scoped approval allows single application using expected revision. For amendments, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for amendment_reason.rs, amendment_request.rs, approval_invalidation.rs, change_order.rs, commercial_term_change.rs, completion.rs, customer_change.rs, delivery_change.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
