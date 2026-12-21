# Ownership

This file owns the simulation module surface contract for Logistics `simulation`. The planned target `src/simulation/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 2303.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Expose the mapped child interfaces: `assumptions.rs`, `capacity_model.rs`, `carrier_model.rs`, `comparison.rs`, `cost_reference_model.rs`, `demand_model.rs`, `disruption_model.rs`, `network_model.rs`, `results.rs`, `scenario.rs`, `shipment_flow_model.rs`, `simulation_request.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Simulation result is not independent evidence of dispatch or receipt.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
simulation module surface
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible simulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Simulate repeated requests for twelve versus qualified ten slots. Mark all outcomes synthetic and two unallocated; no carrier, financial or route changes.

Original acceptance context: Apply [L](../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
