<!-- Src Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `channel_performance_view.rs`, `commercial_commitment_view.rs`, `customer_sales_view.rs`, `financial_reference_view.rs`, `opportunity_pipeline.rs`, `order_register.rs`, `outstanding_fulfilment.rs`, `outstanding_orders.rs`, `product_sales_view.rs`, `projection_reconciliation.rs`, `quotation_register.rs`, `returns_view.rs`, `sales_summary.rs`, `salesperson_performance_view.rs`. The pinned owner design declares `src/projections/mod.rs` at line 2319.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `channel_performance_view.rs`, `commercial_commitment_view.rs`, `customer_sales_view.rs`, `financial_reference_view.rs`, `opportunity_pipeline.rs`, `order_register.rs`, `outstanding_fulfilment.rs`, `outstanding_orders.rs`, `product_sales_view.rs`, `projection_reconciliation.rs`, `quotation_register.rs`, `returns_view.rs`, `sales_summary.rs`, `salesperson_performance_view.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `channel_performance_view.rs`, `commercial_commitment_view.rs`, `customer_sales_view.rs`, `financial_reference_view.rs`, `opportunity_pipeline.rs`, `order_register.rs`, `outstanding_fulfilment.rs`, `outstanding_orders.rs`, `product_sales_view.rs`, `projection_reconciliation.rs`, `quotation_register.rs`, `returns_view.rs`, `sales_summary.rs`, `salesperson_performance_view.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified facts and owner receipts
   ↓
Src Projections module boundary
   ↓
Sales and authorized reporting reads
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by stable source sequence and readable key. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for snapshot/watermark, scope, coverage and independent evidence states. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Snapshot correctness. Page a currency-specific approved projection at fixed watermark and record independent settlement while reading. Existing cursor retains original authorized snapshot, new query sees qualified changes; missing cost remains unknown, not zero. In a synthetic composition fixture, import each previously qualified child (`channel_performance_view.rs`, `commercial_commitment_view.rs`, `customer_sales_view.rs`, `financial_reference_view.rs`, `opportunity_pipeline.rs`, `order_register.rs`, `outstanding_fulfilment.rs`, `outstanding_orders.rs`, `product_sales_view.rs`, `projection_reconciliation.rs`, `quotation_register.rs`, `returns_view.rs`, `sales_summary.rs`, `salesperson_performance_view.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
