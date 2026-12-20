<!-- Cancellations interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped cancellations public surface, including cancellation_eligibility.rs, cancellation_reason.rs, cancellation_request.rs, completion.rs, contractual_consequence.rs, credit_note_reference.rs, customer_confirmation.rs, partial_cancellation.rs, refund_reference.rs, reservation_release_reference.rs. The pinned owner design declares `src/cancellations/mod.rs` at line 1719.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `cancellation_eligibility.rs`, `cancellation_reason.rs`, `cancellation_request.rs`, `completion.rs`, `contractual_consequence.rs`, `credit_note_reference.rs`, `customer_confirmation.rs`, `partial_cancellation.rs`, `refund_reference.rs`, `reservation_release_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
validated requests and qualified disposition
   ↓
Cancellations interface boundary
   ↓
Sales and fulfilment readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by line ID, original operation and owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for object and line, exact quantity, reason, status and receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial cancellation. Cancel three outstanding units of an order with six already accepted and four outstanding. Preserve six accepted and one open after valid cancellation; stock release is a separate receipt and no refund is inferred. For cancellations, use the following isolated fixture assertion: Import the named documented public surface for cancellation_eligibility.rs, cancellation_reason.rs, cancellation_request.rs, completion.rs, contractual_consequence.rs, credit_note_reference.rs, customer_confirmation.rs, partial_cancellation.rs, refund_reference.rs, reservation_release_reference.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
