<!-- Pricing; planned design only, no implementation claimed. -->

# Ownership

This file owns the pricing module public surface, including channel_price_reference.rs, contract_price_reference.rs, cost_reference.rs, currency_price_reference.rs, customer_price_reference.rs, margin_reference.rs, negotiated_price_reference.rs, price_override_evidence.rs. The pinned owner design declares `src/pricing/mod.rs` at line 1001.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `channel_price_reference.rs`, `contract_price_reference.rs`, `cost_reference.rs`, `currency_price_reference.rs`, `customer_price_reference.rs`, `margin_reference.rs`, `negotiated_price_reference.rs`, `price_override_evidence.rs`, `price_override_request.rs`, `price_reference.rs`, `price_request.rs`, `price_snapshot.rs`, `price_validity.rs`, `quantity_price_reference.rs`, `tax_reference.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
approved Catalogue, Taxation and accepted price editions
   ↓
Pricing
   ↓
Sales quote and order acceptance
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by line ID and applied price edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for exact money/currency, applied terms, rounding and policy edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Exact prices and discounts. Accept explicit USD 0.03 bundle allocation at USD 0.01 and USD 0.02 under approved policy; replay preserves both. Mixed currency without owner conversion and absent tax basis do not silently default. Draft override without approval cannot change accepted amount. For pricing, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for channel_price_reference.rs, contract_price_reference.rs, cost_reference.rs, currency_price_reference.rs, customer_price_reference.rs, margin_reference.rs, negotiated_price_reference.rs, price_override_evidence.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
