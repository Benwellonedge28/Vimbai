<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `dispute_query.rs`, `evidence_query.rs`, `filters.rs`, `fulfilment_query.rs`, `historical_query.rs`, `matching_query.rs`, `order_query.rs`, `pagination.rs`, `query_context.rs`, `requisition_query.rs`, `sorting.rs`, `supplier_query.rs`, `tender_query.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2243.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Expose the mapped child interfaces: `dispute_query.rs`, `evidence_query.rs`, `filters.rs`, `fulfilment_query.rs`, `historical_query.rs`, `matching_query.rs`, `order_query.rs`, `pagination.rs`, `query_context.rs`, `requisition_query.rs`, `sorting.rs`, `supplier_query.rs`, `tender_query.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `dispute_query.rs`, `evidence_query.rs`, `filters.rs`, `fulfilment_query.rs`, `historical_query.rs`, `matching_query.rs`, `order_query.rs`, `pagination.rs`, `query_context.rs`, `requisition_query.rs`, `sorting.rs`, `supplier_query.rs`, `tender_query.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Src Queries module boundary
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. In a synthetic composition fixture, import each previously qualified child (`dispute_query.rs`, `evidence_query.rs`, `filters.rs`, `fulfilment_query.rs`, `historical_query.rs`, `matching_query.rs`, `order_query.rs`, `pagination.rs`, `query_context.rs`, `requisition_query.rs`, `sorting.rs`, `supplier_query.rs`, `tender_query.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
