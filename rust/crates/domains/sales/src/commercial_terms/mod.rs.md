<!-- Commercial terms; planned design only, no implementation claimed. -->

# Ownership

This file owns the commercial terms module public surface, including acceptance_terms.rs, credit_terms_reference.rs, currency_terms.rs, delivery_terms.rs, discount_terms.rs, pricing_terms.rs, quantity_terms.rs, return_terms.rs. The pinned owner design declares `src/commercial_terms/mod.rs` at line 1870.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `acceptance_terms.rs`, `credit_terms_reference.rs`, `currency_terms.rs`, `delivery_terms.rs`, `discount_terms.rs`, `pricing_terms.rs`, `quantity_terms.rs`, `return_terms.rs`, `risk_transfer_reference.rs`, `settlement_terms.rs`, `tax_terms_reference.rs`, `termination_terms.rs`, `terms.rs`, `terms_version.rs`, `title_transfer_reference.rs`, `validation.rs`, `warranty_terms.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
accepted commercial policy and independent legal/tax owners
   ↓
Commercial terms
   ↓
sales conversion and fulfilment readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by terms edition and effective time. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for term edition, qualifier, pricing/quantity basis and applicable interval. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Immutable accepted commercial terms. Issue quote V1 at USD 40 and V2 at USD 45. Accept still-valid V1 under exact policy then convert once to one order. Issuing V2 alone must not reprice or convert V1. Expired or wrong-Book versions are rejected. For commercial terms, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for acceptance_terms.rs, credit_terms_reference.rs, currency_terms.rs, delivery_terms.rs, discount_terms.rs, pricing_terms.rs, quantity_terms.rs, return_terms.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
