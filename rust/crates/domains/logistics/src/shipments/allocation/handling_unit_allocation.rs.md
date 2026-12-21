<!-- Logistics handling unit allocation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the handling unit allocation contract for Logistics `shipments/allocation`. The planned target `src/shipments/allocation/handling_unit_allocation.rs` appears in the pinned master at source line 754.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Carry handling unit allocation with exact qualified currency/units, calculation basis and owner edition. Unknown or incompatible basis cannot be interpreted as an observed zero.

# Integration

~~~text
qualified civilian requirements, time windows and constraint evidence
   ↓
Logistics handling unit allocation contract
   ↓
inert shipment plan and human review
~~~

# Scalability

No semantic limit is imposed on eligible handling unit allocation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Plan requests 12 spaces from a carrier with qualified availability of 10. Report two unallocated spaces; do not silently overbook or turn the plan into live instructions. Verify the handling unit allocation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
