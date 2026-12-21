<!-- Environmental impact; planned design only, no implementation claimed. -->

# Ownership

This file owns the environmental impact contract for Logistics `optimisation/objectives`. The pinned owner design declares `src/optimisation/objectives/environmental_impact.rs` at line 1010.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Attach environmental impact to the exact named optimisation / objectives boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified civilian requirements, time windows and constraint evidence
   ↓
Environmental impact
   ↓
inert shipment plan and human review
~~~

# Scalability

No semantic limit is imposed on eligible environmental impact work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original named scenario: Plan requests 12 spaces from a carrier with qualified availability of 10. Report two unallocated spaces; do not silently overbook or turn the plan into live instructions. Module-only assertion: A verified estimate and a missing estimate cannot be compared by giving the missing source zero impact; attach coverage to the advisory rank.
