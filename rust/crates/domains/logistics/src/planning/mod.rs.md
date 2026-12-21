<!-- Src Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `approval.rs`, `planning_context.rs`, `planning_horizon.rs`, `publication.rs`, `revision.rs`, `scenario.rs`, `validation.rs`. The pinned owner design declares `src/planning/mod.rs` at line 963.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Expose the mapped child interfaces: `approval.rs`, `capacity_planning/`, `distribution_planning/`, `planning_context.rs`, `planning_horizon.rs`, `publication.rs`, `revision.rs`, `scenario.rs`, `service_planning/`, `shipment_planning/`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `approval.rs`, `planning_context.rs`, `planning_horizon.rs`, `publication.rs`, `revision.rs`, `scenario.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified civilian requirements, time windows and constraint evidence
   ↓
Src Planning module boundary
   ↓
inert shipment plan and human review
~~~

# Scalability

No semantic limit is imposed on eligible planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Plan requests 12 spaces from a carrier with qualified availability of 10. Report two unallocated spaces; do not silently overbook or turn the plan into live instructions. In a synthetic composition fixture, import each previously qualified child (`approval.rs`, `planning_context.rs`, `planning_horizon.rs`, `publication.rs`, `revision.rs`, `scenario.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
