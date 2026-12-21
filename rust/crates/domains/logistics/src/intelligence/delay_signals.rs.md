<!-- Delay signals; planned design only, no implementation claimed. -->

# Ownership

This file owns the delay signals contract for Logistics `intelligence`. The pinned owner design declares `src/intelligence/delay_signals.rs` at line 2277.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Attach delay signals to the exact named intelligence boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified civilian requirements, time windows and constraint evidence
   ↓
Delay signals
   ↓
inert shipment plan and human review
~~~

# Scalability

No semantic limit is imposed on eligible delay signals work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original named scenario: Plan requests 12 spaces from a carrier with qualified availability of 10. Report two unallocated spaces; do not silently overbook or turn the plan into live instructions. Module-only assertion: Planned arrival at 09:00 and latest qualified observation at 10:00 are different facts. A stale projected delay is not accepted delivery evidence.
