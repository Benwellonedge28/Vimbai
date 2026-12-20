<!-- Src Matching Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `invoice_allocation.rs`, `line_allocation.rs`, `receipt_allocation.rs`. The pinned owner design declares `src/matching/allocation/mod.rs` at line 1309.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `invoice_allocation.rs`, `line_allocation.rs`, `receipt_allocation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `invoice_allocation.rs`, `line_allocation.rs`, `receipt_allocation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved order, receipt, inspection and invoice sources
   ↓
Src Matching Allocation module boundary
   ↓
match and qualified exception reviewers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped line and stable qualifying allocation revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for order/invoice/receipt IDs, exact price/units, evidence kind and variance. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Discrepant bill and exact price. With accepted 9 units at USD 2.50 and supplier invoice for USD 25.00, only USD 22.50 is supported. Report USD 2.50 variance; held unit cannot qualify without evidence. Equal invoice amount from wrong supplier/Book or incompatible unit still fails, even within numeric tolerance. In a synthetic composition fixture, import each previously qualified child (`invoice_allocation.rs`, `line_allocation.rs`, `receipt_allocation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
