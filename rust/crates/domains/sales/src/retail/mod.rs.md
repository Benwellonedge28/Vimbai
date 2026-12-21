<!-- Retail interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped retail public surface, including barcode_reference.rs, basket_reference.rs, counter_sale.rs, mixed_basket.rs, price_override_reference.rs, receipt_request.rs, reconciliation.rs, resumed_sale.rs, retail_sale.rs, settlement_reference.rs. The pinned owner design declares `src/retail/mod.rs` at line 1326.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `barcode_reference.rs`, `basket_reference.rs`, `counter_sale.rs`, `mixed_basket.rs`, `price_override_reference.rs`, `receipt_request.rs`, `reconciliation.rs`, `resumed_sale.rs`, `retail_sale.rs`, `settlement_reference.rs`, `suspended_sale.rs`, `taking_reference.rs`, `till_reference.rs`, `variable_quantity_item.rs`, `walk_in_customer.rs`, `weighed_item.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized POS and store sources
   ↓
Retail interface boundary
   ↓
Sales shared command and reconciliation ports
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by sale operation and committed line/receipt structure. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for source session, line IDs, units, amount and independent owner statuses. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Offline retail and duplicate intake. Capture 1.250 kg in a suspended basket, resume at new pricing and require explicit acceptance of changed exact price. Duplicate POS/channel submissions with same canonical operation yield one sale; change the payload with same ID and reject. A POS synchronization outcome does not establish stock movement or posting. For retail, use the following isolated fixture assertion: Import the named documented public surface for barcode_reference.rs, basket_reference.rs, counter_sale.rs, mixed_basket.rs, price_override_reference.rs, receipt_request.rs, reconciliation.rs, resumed_sale.rs, retail_sale.rs, settlement_reference.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
