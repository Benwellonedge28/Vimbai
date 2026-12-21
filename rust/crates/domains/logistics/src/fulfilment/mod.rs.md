<!-- Src Fulfilment composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src fulfilment module surface and declared child composition, including `acceptance_evidence.rs`, `backorder_reference.rs`, `completion.rs`, `delivery_status.rs`, `fulfilment_assignment.rs`, `fulfilment_plan.rs`, `fulfilment_requirement.rs`, `partial_fulfilment.rs`, `preparation_status.rs`, `reconciliation.rs`, `shipment_status.rs`, `split_fulfilment.rs`, `substitution_reference.rs`. The pinned owner design declares `src/fulfilment/mod.rs` at line 1120.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. Expose the mapped child interfaces: `acceptance_evidence.rs`, `backorder_reference.rs`, `completion.rs`, `delivery_status.rs`, `fulfilment_assignment.rs`, `fulfilment_plan.rs`, `fulfilment_requirement.rs`, `partial_fulfilment.rs`, `preparation_status.rs`, `reconciliation.rs`, `shipment_status.rs`, `split_fulfilment.rs`, `substitution_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Keep the previously verified interfaces `acceptance_evidence.rs`, `backorder_reference.rs`, `completion.rs`, `delivery_status.rs`, `fulfilment_assignment.rs`, `fulfilment_plan.rs`, `fulfilment_requirement.rs`, `partial_fulfilment.rs`, `preparation_status.rs`, `reconciliation.rs`, `shipment_status.rs`, `split_fulfilment.rs`, `substitution_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped authorized handover and movement observations
   ↓
Src Fulfilment composition boundary
   ↓
qualification of custody and Logistics completion
~~~

# Scalability

No semantic limit is imposed on eligible fulfilment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ten cartons dispatched; warehouse confirms receipt of eight and accepts seven. Report 10 dispatched, 8 custody received, 7 accepted. Unconfirmed cartons and held one remain separate. Exercise the composition with the verified neighboring interfaces `acceptance_evidence.rs`, `backorder_reference.rs`, `completion.rs`, `delivery_status.rs`, `fulfilment_assignment.rs`, `fulfilment_plan.rs`, `fulfilment_requirement.rs`, `partial_fulfilment.rs`, `preparation_status.rs`, `reconciliation.rs`, `shipment_status.rs`, `split_fulfilment.rs`, `substitution_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
