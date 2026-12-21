<!-- Context interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped context public surface, including authority_context.rs, book_context.rs, branch_context.rs, channel_context.rs, currency_context.rs, customer_context.rs, department_context.rs, jurisdiction_context.rs, organisation_context.rs, reference_snapshot.rs. The pinned owner design declares `src/context/mod.rs` at line 672.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `authority_context.rs`, `book_context.rs`, `branch_context.rs`, `channel_context.rs`, `currency_context.rs`, `customer_context.rs`, `department_context.rs`, `jurisdiction_context.rs`, `organisation_context.rs`, `reference_snapshot.rs`, `sales_context.rs`, `salesperson_context.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
Book, tenant, entity and scope owners
   ↓
Context interface boundary
   ↓
commercial command validator
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, effective date and accepted editions. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for Book, actor, jurisdiction and authority edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Book and customer scope. Configure Personal, Household, Community, Hustle, Sole Trader and Company with independent authorized grants. One matching customer label in another tenant must not resolve. Revoked caller cannot view a prior receipt by replay even if original operation is known. For context, use the following isolated fixture assertion: Import the named documented public surface for authority_context.rs, book_context.rs, branch_context.rs, channel_context.rs, currency_context.rs, customer_context.rs, department_context.rs, jurisdiction_context.rs, organisation_context.rs, reference_snapshot.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
