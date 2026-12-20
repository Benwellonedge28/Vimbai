<!-- Src Pricing module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named pricing module interfaces, including `accepted_price_snapshot.rs`, `catalogue_price_reference.rs`, `contract_price_reference.rs`, `price_adjustment_evidence.rs`, `price_discrepancy.rs`, `price_evidence.rs`, `quantity_price_reference.rs`, `supplier_offer_reference.rs`, `unit_price_reference.rs`, `validation.rs`. The pinned owner design declares `src/pricing/mod.rs` at line 1179.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `accepted_price_snapshot.rs`, `catalogue_price_reference.rs`, `contract_price_reference.rs`, `price_adjustment_evidence.rs`, `price_discrepancy.rs`, `price_evidence.rs`, `quantity_price_reference.rs`, `supplier_offer_reference.rs`, `unit_price_reference.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Expose each previously verified child interface only in its declared role: `accepted_price_snapshot.rs`, `catalogue_price_reference.rs`, `contract_price_reference.rs`, `price_adjustment_evidence.rs`, `price_discrepancy.rs`, `price_evidence.rs`, `quantity_price_reference.rs`, `supplier_offer_reference.rs`, `unit_price_reference.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved quote, contract and catalogue evidence
   ↓
Src Pricing module boundary
   ↓
matching and Purchases snapshots
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by line and accepted price revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for source edition, exact amount/currency, basis and quantities. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Discrepant bill and exact price. With accepted 9 units at USD 2.50 and supplier invoice for USD 25.00, only USD 22.50 is supported. Report USD 2.50 variance; held unit cannot qualify without evidence. Equal invoice amount from wrong supplier/Book or incompatible unit still fails, even within numeric tolerance. In a synthetic composition fixture, import each previously qualified child (`accepted_price_snapshot.rs`, `catalogue_price_reference.rs`, `contract_price_reference.rs`, `price_adjustment_evidence.rs`, `price_discrepancy.rs`, `price_evidence.rs`, `quantity_price_reference.rs`, `supplier_offer_reference.rs`, `unit_price_reference.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
