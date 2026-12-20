<!-- Customers; planned design only, no implementation claimed. -->

# Ownership

This file owns the customers module public surface, including account_reference.rs, commercial_preferences.rs, communication_preferences.rs, customer_group.rs, customer_reference.rs, customer_relationship.rs, customer_segment.rs, customer_status.rs. The pinned owner design declares `src/customers/mod.rs` at line 763.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `account_reference.rs`, `commercial_preferences.rs`, `communication_preferences.rs`, `customer_group.rs`, `customer_reference.rs`, `customer_relationship.rs`, `customer_segment.rs`, `customer_status.rs`, `eligibility_reference.rs`, `preferred_terms.rs`, `purchasing_history_reference.rs`, `relationship_revision.rs`, `relationships`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified identity and customer relationship owners
   ↓
Customers
   ↓
customer-scoped Sales planner
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by customer ID and effective relationship edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for party ID, relationship edition, consent and eligibility. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Book and customer scope. Configure Personal, Household, Community, Hustle, Sole Trader and Company with independent authorized grants. One matching customer label in another tenant must not resolve. Revoked caller cannot view a prior receipt by replay even if original operation is known. For customers, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for account_reference.rs, commercial_preferences.rs, communication_preferences.rs, customer_group.rs, customer_reference.rs, customer_relationship.rs, customer_segment.rs, customer_status.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
