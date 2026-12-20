<!-- After sales; planned design only, no implementation claimed. -->

# Ownership

This file owns the after sales module public surface, including closure.rs, complaint_reference.rs, corrective_action_reference.rs, customer_feedback.rs, follow_up_reference.rs, renewal_opportunity.rs, replacement_request.rs, satisfaction_record.rs. The pinned owner design declares `src/after_sales/mod.rs` at line 1805.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `closure.rs`, `complaint_reference.rs`, `corrective_action_reference.rs`, `customer_feedback.rs`, `follow_up_reference.rs`, `renewal_opportunity.rs`, `replacement_request.rs`, `satisfaction_record.rs`, `service_request.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved support and independent owner evidence
   ↓
After sales
   ↓
qualified after-sale reviews
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by case revision and original event ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for case scope, original line, source IDs and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Returns and exchanges. Receive only one of two authorized return units and reject a second same-line over-return. Keep one returned, one pending, no inferred restock. Replacement order and credit note stay distinct; a credit note does not settle a refund. For after sales, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for closure.rs, complaint_reference.rs, corrective_action_reference.rs, customer_feedback.rs, follow_up_reference.rs, renewal_opportunity.rs, replacement_request.rs, satisfaction_record.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
