<!-- Execution interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped execution public surface, including advance_sale.rs, asset_sale.rs, backorder.rs, commercial_outcome.rs, credit_sale.rs, deferred_sale.rs, direct_sale.rs, immediate_sale.rs, instalment_sale.rs, layaway.rs. The pinned owner design declares `src/execution/mod.rs` at line 1297.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `advance_sale.rs`, `asset_sale.rs`, `backorder.rs`, `commercial_outcome.rs`, `credit_sale.rs`, `deferred_sale.rs`, `direct_sale.rs`, `immediate_sale.rs`, `instalment_sale.rs`, `layaway.rs`, `made_to_order.rs`, `pre_order.rs`, `reconciliation.rs`, `sale_confirmation.rs`, `sale_execution.rs`, `sale_request.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
authorized order and qualified downstream effects
   ↓
Execution interface boundary
   ↓
Sales outcome readers and Accounting inputs
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped original operation ID and accepted version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for operation/line ID and separate owner receipts, exact units and money. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Paid label versus posting. Local invoice records USD 25 covering the outstanding amount and returns paid, with journal_posted false. Sales shows owner-reported invoice status without claiming independent settlement or posted journal. Drop a qualified owner reply after commit and resolve original operation without duplication. For execution, use the following isolated fixture assertion: Import the named documented public surface for advance_sale.rs, asset_sale.rs, backorder.rs, commercial_outcome.rs, credit_sale.rs, deferred_sale.rs, direct_sale.rs, immediate_sale.rs, instalment_sale.rs, layaway.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
