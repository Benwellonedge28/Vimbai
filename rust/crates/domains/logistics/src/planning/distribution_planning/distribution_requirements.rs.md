<!-- Distribution Requirements evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the distribution requirements contract for Logistics `planning/distribution_planning`. The pinned owner design declares `src/planning/distribution_planning/distribution_requirements.rs` at line 988.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Map exact destination, interval and quantity instead of letting another destination fill a missing requirement.

# Integration

~~~text
qualified civilian requirements, time windows and constraint evidence
   ↓
Distribution Requirements evidence boundary
   ↓
inert shipment plan and human review
~~~

# Scalability

No semantic limit is imposed on eligible distribution requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Plan requests 12 spaces from a carrier with qualified availability of 10. Report two unallocated spaces; do not silently overbook or turn the plan into live instructions. Proposed boundary test: North needs eight and South six. Allocation to North does not fill South even with sufficient total capacity.
