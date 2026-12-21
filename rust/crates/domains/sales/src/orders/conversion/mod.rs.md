<!-- Orders conversion; planned design only, no implementation claimed. -->

# Ownership

This file owns the orders conversion module public surface, including from_agreement.rs, from_basket.rs, from_external_order.rs, from_offer.rs, from_quotation.rs. The pinned owner design declares `src/orders/conversion/mod.rs` at line 1202.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `from_agreement.rs`, `from_basket.rs`, `from_external_order.rs`, `from_offer.rs`, `from_quotation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved offer/basket/agreement and eligibility evidence
   ↓
Orders conversion
   ↓
Sales writers and fulfilment readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by order, line, accepted operation identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for order/line IDs, source edition, exact inputs, scope and acceptance state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Last unit and outcome uncertainty. Race two orders for one qualified inventory unit. At most one accepts the stock reservation. A timeout of the winning operation must be resolved under its original scope before attempting new writes. Rejected order remains a distinct commercial outcome. For orders conversion, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for from_agreement.rs, from_basket.rs, from_external_order.rs, from_offer.rs, from_quotation.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
