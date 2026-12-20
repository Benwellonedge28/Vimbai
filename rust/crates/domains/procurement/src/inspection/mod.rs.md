<!-- Src Inspection composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `certificate_reference.rs`, `condition_check.rs`, `inspection.rs`, `inspection_plan.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `nonconformance.rs`, `quality_check.rs`, `quantity_check.rs`, `reinspection.rs`, `sample_reference.rs`, `specification_check.rs`. The pinned owner design declares `src/inspection/mod.rs` at line 1445.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Separate ordered, dispatched, received, inspected, accepted and rejected quantities. Approved inspection or arrival is not acceptance; Inventory owns durable stock movements. Match exact same line, eligible acceptance, scope, currency and quantity. Returns reference original accepted records. Expose the mapped child interfaces: `certificate_reference.rs`, `condition_check.rs`, `inspection.rs`, `inspection_plan.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `nonconformance.rs`, `quality_check.rs`, `quantity_check.rs`, `reinspection.rs`, `sample_reference.rs`, `specification_check.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Preserve child authority for `certificate_reference.rs`, `condition_check.rs`, `inspection.rs`, `inspection_plan.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `nonconformance.rs`, `quality_check.rs`, `quantity_check.rs`, `reinspection.rs`, `sample_reference.rs`, `specification_check.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
scoped order, actual receipts and verified inspection evidence
   ↓
Src Inspection composition contract
   ↓
acceptance reconciliation and payable candidate
~~~

# Scalability

No semantic limit is imposed on eligible inspection module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityExceeded`, `AcceptanceMissing`, `MatchAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `LineId`, `ShipmentRef`, `ReceivedRef`, `InspectionRef`, `AcceptedQuantity`, `Unit`, `Scope`, `InvoiceRef`, `MatchStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** 12 ordered, 10 dispatched/received, 9 accepted and 1 held. Three remain unaccepted against order; at USD 2.50 each a USD 25 supplier bill has USD 22.50 acceptance evidence and USD 2.50 discrepancy. No payable or payment from dispatch alone. Independently exercise the boundary with `certificate_reference.rs`, `condition_check.rs`, `inspection.rs`, `inspection_plan.rs`, `inspection_requirement.rs`, `inspection_result.rs`, `nonconformance.rs`, `quality_check.rs`, `quantity_check.rs`, `reinspection.rs`, `sample_reference.rs`, `specification_check.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
