# Ownership

This file owns the carrier selection contract for Logistics `optimisation/problems`. The planned target `src/optimisation/problems/carrier_selection.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at pinned source line 1023.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Attach carrier selection to the exact named optimisation / problems boundary, keeping claimed, accepted and independently verified status separate.

A candidate result depends on qualified capacity in the chosen time window, not lowest promised rate.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
carrier selection
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible carrier selection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare cheaper carrier with ten spaces and higher-price carrier with unrelated window. Against request twelve, keep two unallocated and emit no carrier instruction.

Original acceptance context: Apply [L](../../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
