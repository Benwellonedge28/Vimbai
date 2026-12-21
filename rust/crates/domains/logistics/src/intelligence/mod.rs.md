# Ownership

This file owns the intelligence module surface contract for Logistics `intelligence`. The planned target `src/intelligence/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 2275.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Expose the mapped child interfaces: `capacity_signals.rs`, `carrier_performance_signals.rs`, `cold_chain_signals.rs`, `consolidation_signals.rs`, `cost_anomaly_signals.rs`, `damage_signals.rs`, `delay_signals.rs`, `delivery_failure_signals.rs`, `explanation.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `shipment_signals.rs`, `shortage_signals.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Planning insight identifies demand and receipted availability separately from execution.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
intelligence module surface
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible intelligence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Suggest routine plan for twelve shipping spaces with evidence ten. Emit ten feasible and two unallocated as advisory counts, preserving work and Book records without actual booking.

Original acceptance context: Apply [L](../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
