<!-- Logistics recommendation validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recommendation validation contract for Logistics `intelligence`. The planned target `src/intelligence/recommendation_validation.rs` appears in the pinned master at source line 2287.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Attach recommendation validation to the exact named intelligence boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified civilian requirements, time windows and constraint evidence
   ↓
Logistics recommendation validation contract
   ↓
inert shipment plan and human review
~~~

# Scalability

No semantic limit is imposed on eligible recommendation validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Plan requests 12 spaces from a carrier with qualified availability of 10. Report two unallocated spaces; do not silently overbook or turn the plan into live instructions. Verify the recommendation validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
