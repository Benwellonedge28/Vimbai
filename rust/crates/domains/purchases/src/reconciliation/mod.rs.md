<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_reconciliation.rs`, `asset_reconciliation.rs`, `budget_reconciliation.rs`, `discount_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `payable_reconciliation.rs`, `price_reconciliation.rs`, `purchase_reconciliation.rs`, `quantity_reconciliation.rs`, `receipt_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `supplier_invoice_reconciliation.rs`, `tax_reconciliation.rs`, `verification.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 2141.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `accounting_reconciliation.rs`, `asset_reconciliation.rs`, `budget_reconciliation.rs`, `discount_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `payable_reconciliation.rs`, `price_reconciliation.rs`, `purchase_reconciliation.rs`, `quantity_reconciliation.rs`, `receipt_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `settlement_reconciliation.rs`, `supplier_invoice_reconciliation.rs`, `tax_reconciliation.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `accounting_reconciliation.rs`, `asset_reconciliation.rs`, `budget_reconciliation.rs`, `discount_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `payable_reconciliation.rs`, `price_reconciliation.rs`, `purchase_reconciliation.rs`, `quantity_reconciliation.rs`, `receipt_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `supplier_invoice_reconciliation.rs`, `tax_reconciliation.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified original purchase and owner evidence
   ↓
Src Reconciliation module boundary
   ↓
authorized review and correction requests
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by snapshot, original reference and authority result. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for source IDs, versions, dimensions, mismatch and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Unknown cross-crate outcome and correction. Lose a qualified invoice or stock outcome after durable owner commit. Lookup original operation and confirm if appropriate; no duplicate invoice/stock/ledger. Wrong scope or schema stays blocked. A correction must link original effect and qualified owner revision. In a synthetic composition fixture, import each previously qualified child (`accounting_reconciliation.rs`, `asset_reconciliation.rs`, `budget_reconciliation.rs`, `discount_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `payable_reconciliation.rs`, `price_reconciliation.rs`, `purchase_reconciliation.rs`, `quantity_reconciliation.rs`, `receipt_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `supplier_invoice_reconciliation.rs`, `tax_reconciliation.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
