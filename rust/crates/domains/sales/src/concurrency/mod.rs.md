<!-- Concurrency interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped concurrency public surface, including aggregate_revision.rs, concurrent_amendment.rs, concurrent_basket.rs, concurrent_fulfilment.rs, concurrent_order.rs, concurrent_return.rs, conflict_detection.rs, duplicate_operation.rs, idempotency_contract.rs, optimistic_concurrency.rs. The pinned owner design declares `src/concurrency/mod.rs` at line 2486.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `aggregate_revision.rs`, `concurrent_amendment.rs`, `concurrent_basket.rs`, `concurrent_fulfilment.rs`, `concurrent_order.rs`, `concurrent_return.rs`, `conflict_detection.rs`, `duplicate_operation.rs`, `idempotency_contract.rs`, `optimistic_concurrency.rs`, `promotion_redemption_coordination.rs`, `reconciliation.rs`, `reservation_coordination.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized Sales mutations and scoped writer acknowledgments
   ↓
Concurrency interface boundary
   ↓
Sales writer and retry consumer
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by authority commit and aggregate revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for operation ID, aggregate, expected revision, effect and conflict kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Parallel sale and return guards. Run two accepted return requests against one remaining unit and same base revision. One qualifying owner commits; loser gets conflict, no return or credit. Capture exact idempotent winning receipt and reject payload change under same ID. For concurrency, use the following isolated fixture assertion: Import the named documented public surface for aggregate_revision.rs, concurrent_amendment.rs, concurrent_basket.rs, concurrent_fulfilment.rs, concurrent_order.rs, concurrent_return.rs, conflict_detection.rs, duplicate_operation.rs, idempotency_contract.rs, optimistic_concurrency.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
