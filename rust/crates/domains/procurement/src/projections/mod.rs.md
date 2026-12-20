<!-- Src Projections module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named projections module interfaces, including `commitment_reference_view.rs`, `expenditure_reference_view.rs`, `matching_exception_view.rs`, `outstanding_deliveries.rs`, `outstanding_orders.rs`, `procurement_cycle_view.rs`, `procurement_summary.rs`, `projection_reconciliation.rs`, `purchase_order_register.rs`, `requisition_pipeline.rs`, `sourcing_pipeline.rs`, `supplier_performance_view.rs`, `tender_pipeline.rs`. The pinned owner design declares `src/projections/mod.rs` at line 2263.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Disputed, claimed, approved, received and settled are independent. Assess data, not legal status or live commercial consequences. Metrics use complete authorized scope and do not reveal bid/claim information outside intended audience. Expose the mapped child interfaces: `commitment_reference_view.rs`, `expenditure_reference_view.rs`, `matching_exception_view.rs`, `outstanding_deliveries.rs`, `outstanding_orders.rs`, `procurement_cycle_view.rs`, `procurement_summary.rs`, `projection_reconciliation.rs`, `purchase_order_register.rs`, `requisition_pipeline.rs`, `sourcing_pipeline.rs`, `supplier_performance_view.rs`, `tender_pipeline.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `commitment_reference_view.rs`, `expenditure_reference_view.rs`, `matching_exception_view.rs`, `outstanding_deliveries.rs`, `outstanding_orders.rs`, `procurement_cycle_view.rs`, `procurement_summary.rs`, `projection_reconciliation.rs`, `purchase_order_register.rs`, `requisition_pipeline.rs`, `sourcing_pipeline.rs`, `supplier_performance_view.rs`, `tender_pipeline.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified purchase, supplier and dispute records
   ↓
Src Projections module boundary
   ↓
reviewable procurement performance and case views
~~~

# Scalability

No semantic limit is imposed on eligible projections module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `DisputeUnreviewed`, `SourceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `Scope`, `Period`, `PolicyEdition`, `MetricBasis`, `Currency`, `Coverage`, `DecisionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Supplier performance sees 10 dispatches but only seven confirmed receipts; receipt completion uses its own denominator and evidence. A risk signal cannot suspend or award a supplier. In a synthetic composition fixture, import each previously qualified child (`commitment_reference_view.rs`, `expenditure_reference_view.rs`, `matching_exception_view.rs`, `outstanding_deliveries.rs`, `outstanding_orders.rs`, `procurement_cycle_view.rs`, `procurement_summary.rs`, `projection_reconciliation.rs`, `purchase_order_register.rs`, `requisition_pipeline.rs`, `sourcing_pipeline.rs`, `supplier_performance_view.rs`, `tender_pipeline.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
