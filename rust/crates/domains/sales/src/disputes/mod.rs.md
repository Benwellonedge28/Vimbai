<!-- Disputes; planned design only, no implementation claimed. -->

# Ownership

This file owns the disputes module public surface, including closure.rs, customer_response.rs, dispute_category.rs, disputed_amount_reference.rs, disputed_order_line.rs, disputed_quantity.rs, disputed_terms.rs, escalation_reference.rs. The pinned owner design declares `src/disputes/mod.rs` at line 1827.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `closure.rs`, `customer_response.rs`, `dispute_category.rs`, `disputed_amount_reference.rs`, `disputed_order_line.rs`, `disputed_quantity.rs`, `disputed_terms.rs`, `escalation_reference.rs`, `financial_adjustment_reference.rs`, `resolution_agreement_reference.rs`, `sales_dispute.rs`, `supporting_evidence.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized claims, independently verified sources and review
   ↓
Disputes
   ↓
restricted dispute reads and qualification
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by case revision and accepted decision order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for case ID, line scope, typed disputed quantity/amount and owner dispositions. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Project and warranty evidence. Deliver ten milestone units and obtain approval for eight; send billing input for eight only under qualified terms. A later warranty request for one unit is not authorized repair, replacement, credit or refund. A case closure doesn't settle it. For disputes, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for closure.rs, customer_response.rs, dispute_category.rs, disputed_amount_reference.rs, disputed_order_line.rs, disputed_quantity.rs, disputed_terms.rs, escalation_reference.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
