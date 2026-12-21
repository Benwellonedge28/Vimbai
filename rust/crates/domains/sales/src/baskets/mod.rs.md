<!-- Baskets interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped baskets public surface, including abandonment.rs, add_item.rs, availability_reference.rs, basket.rs, basket_line.rs, basket_revision.rs, bundle_reference.rs, change_quantity.rs, checkout_request.rs, checkout_validation.rs. The pinned owner design declares `src/baskets/mod.rs` at line 1092.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `abandonment.rs`, `add_item.rs`, `availability_reference.rs`, `basket.rs`, `basket_line.rs`, `basket_revision.rs`, `bundle_reference.rs`, `change_quantity.rs`, `checkout_request.rs`, `checkout_validation.rs`, `conversion.rs`, `customer_assignment.rs`, `discount_reference.rs`, `offering_reference.rs`, `price_refresh.rs`, `remove_item.rs`, `resume.rs`, `suspend.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified Catalogue and approved customer draft inputs
   ↓
Baskets interface boundary
   ↓
shared quote/order ports
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by basket ID and line insertion sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for basket and line IDs, draft revision, exact amount/unit and state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Offline retail and duplicate intake. Capture 1.250 kg in a suspended basket, resume at new pricing and require explicit acceptance of changed exact price. Duplicate POS/channel submissions with same canonical operation yield one sale; change the payload with same ID and reject. A POS synchronization outcome does not establish stock movement or posting. For baskets, use the following isolated fixture assertion: Import the named documented public surface for abandonment.rs, add_item.rs, availability_reference.rs, basket.rs, basket_line.rs, basket_revision.rs, bundle_reference.rs, change_quantity.rs, checkout_request.rs, checkout_validation.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
