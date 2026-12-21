# Ownership

This file owns the distribution module surface contract for Logistics `distribution`. The planned target `src/distribution/mod.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 1097.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Expose the mapped child interfaces: `allocation.rs`, `centralised_distribution.rs`, `decentralised_distribution.rs`, `delivery_assignment.rs`, `direct_distribution.rs`, `distribution_order.rs`, `distribution_plan.rs`, `multi_echelon_distribution.rs`, `reconciliation.rs`, `redistribution.rs`, `regional_distribution.rs`, `replenishment_coordination.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Preserve allocated and independently accepted quantities in each location separately.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
distribution module surface
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible distribution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Allocate five to A and five to B; A confirms four and B no receipt. View shows four accepted, one incomplete and five unconfirmed.

Original acceptance context: Apply [L](../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
