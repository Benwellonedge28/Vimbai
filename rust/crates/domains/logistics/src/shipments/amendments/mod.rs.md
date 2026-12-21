# Ownership

This file owns the shipments / amendments module surface contract for Logistics `shipments/amendments`. The planned target `src/shipments/amendments/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at pinned source line 763.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Expose the mapped child interfaces: `carrier_change.rs`, `destination_change.rs`, `quantity_change.rs`, `schedule_change.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Keep prior shipment itinerary and qualifying owner evidence pinned to the version on which they were recorded.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
shipments / amendments module surface
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible shipments / amendments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Draft amendment moves terminal from A to B; A's earlier accepted custody witness remains attached to original edition and does not verify B.

Original acceptance context: Apply [L](../../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
