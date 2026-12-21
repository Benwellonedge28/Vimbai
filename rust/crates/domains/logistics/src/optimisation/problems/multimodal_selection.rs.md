# Ownership

This file owns the multimodal selection contract for Logistics `optimisation/problems`. The planned target `src/optimisation/problems/multimodal_selection.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at pinned source line 1024.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Attach multimodal selection to the exact named optimisation / problems boundary, keeping claimed, accepted and independently verified status separate.

Synthetic transport plan qualifies each leg independently; bottleneck bounds whole plan quantity.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
multimodal selection
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible multimodal selection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For twelve ordinary boxed stationery units, first leg capacity twelve and second ten. Whole candidate covers ten, remainder two and no segment actually scheduled.

Original acceptance context: Apply [L](../../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
