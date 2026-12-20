<!-- Fulfilment interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped fulfilment public surface, including advance_shipping_notice.rs, backorder.rs, delay.rs, delivery_reference.rs, expediting.rs, fulfilment.rs, fulfilment_line.rs, fulfilment_schedule.rs, milestone_progress.rs, outstanding_quantity.rs. The pinned owner design declares `src/fulfilment/mod.rs` at line 1371.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate ordered, dispatched, received, inspected, accepted and rejected quantities. Approved inspection or arrival is not acceptance; Inventory owns durable stock movements. Match exact same line, eligible acceptance, scope, currency and quantity. Returns reference original accepted records. Expose the mapped child interfaces: `advance_shipping_notice.rs`, `backorder.rs`, `completion.rs`, `delay.rs`, `delivery_reference.rs`, `expediting.rs`, `fulfilment.rs`, `fulfilment_line.rs`, `fulfilment_schedule.rs`, `milestone_progress.rs`, `outstanding_quantity.rs`, `over_delivery.rs`, `partial_fulfilment.rs`, `service_completion.rs`, `substitution.rs`, `supplier_confirmation.rs`, `under_delivery.rs`, `works_completion.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
scoped order, actual receipts and verified inspection evidence
   ↓
Fulfilment interface boundary
   ↓
acceptance reconciliation and payable candidate
~~~

# Scalability

No semantic limit is imposed on eligible fulfilment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityExceeded`, `AcceptanceMissing`, `MatchAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `LineId`, `ShipmentRef`, `ReceivedRef`, `InspectionRef`, `AcceptedQuantity`, `Unit`, `Scope`, `InvoiceRef`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. 12 ordered, 10 dispatched/received, 9 accepted and 1 held. Three remain unaccepted against order; at USD 2.50 each a USD 25 supplier bill has USD 22.50 acceptance evidence and USD 2.50 discrepancy. No payable or payment from dispatch alone. For fulfilment, use the following isolated fixture assertion: Import the named documented public surface for advance_shipping_notice.rs, backorder.rs, delay.rs, delivery_reference.rs, expediting.rs, fulfilment.rs, fulfilment_line.rs, fulfilment_schedule.rs, milestone_progress.rs, outstanding_quantity.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
