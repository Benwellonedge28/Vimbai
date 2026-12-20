<!-- Events interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped events public surface, including acceptance_recorded.rs, agreement_established.rs, basket_converted.rs, delivery_confirmed.rs, dispute_opened.rs, enquiry_created.rs, event_contract.rs, exchange_completed.rs, fulfilment_recorded.rs, invoice_requested.rs. The pinned owner design declares `src/events/mod.rs` at line 2344.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `acceptance_recorded.rs`, `agreement_established.rs`, `basket_converted.rs`, `delivery_confirmed.rs`, `dispute_opened.rs`, `enquiry_created.rs`, `event_contract.rs`, `exchange_completed.rs`, `fulfilment_recorded.rs`, `invoice_requested.rs`, `offer_accepted.rs`, `opportunity_created.rs`, `order_amended.rs`, `order_cancelled.rs`, `order_confirmed.rs`, `order_created.rs`, `quotation_accepted.rs`, `quotation_expired.rs`, `quotation_issued.rs`, `recognition_requested.rs`, `reservation_confirmed.rs`, `return_authorised.rs`, `return_requested.rs`, `sales_case_closed.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified durable Sales facts
   ↓
Events interface boundary
   ↓
authorized event consumers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by qualified aggregate sequence and event ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for event ID and kind, scope, fact revision and causal operation. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Outbox crash and replay. Commit one order and its outbox event then stop before publish. Resume at original sequence and duplicate event delivery; observe one order, one logical event, no implicit invoice, and no consumer-effect assertion merely from broker ack. For events, use the following isolated fixture assertion: Import the named documented public surface for acceptance_recorded.rs, agreement_established.rs, basket_converted.rs, delivery_confirmed.rs, dispute_opened.rs, enquiry_created.rs, event_contract.rs, exchange_completed.rs, fulfilment_recorded.rs, invoice_requested.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
