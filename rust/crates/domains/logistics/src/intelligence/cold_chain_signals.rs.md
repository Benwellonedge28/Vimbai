# Ownership

This file owns the cold chain signals contract for Logistics `intelligence`. The planned target `src/intelligence/cold_chain_signals.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at source line 2285.

Exact repository placement verified against [pinned master](../../LOGISTICS-DESIGN.md) line 2285 for `rust/crates/domains/logistics/src/intelligence/cold_chain_signals.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Maintain proposed vs approved booking and itinerary versions; optimization compares permitted in-scope alternatives without dispatch, rerouting, evasion, physical control or arbitrary effects. Unknown capacity stays unqualified. Attach cold chain signals to the exact named intelligence boundary, keeping claimed, accepted and independently verified status separate.

Reconciliation rule: Record only an externally reviewed administrative condition alert label and its opaque evidence ID for ordinary grocery inventory, no sensor parameters or handling instructions.

# Integration

```text
qualified civilian requirements, time windows and constraint evidence
   ↓
cold chain signals
   ↓
inert shipment plan and human review
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible cold chain signals work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConstraintUnqualified`, `CapacityInsufficient`, `PlanStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PlanId`, `ShipmentId`, `CarrierRef`, `Scope`, `CapacityEdition`, `Window`, `ConstraintRef`, `AssumptionEdition`, `PlanningStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A grocery shipment's external review document A remains pending and a separate historical alert B is closed. Expect pending A unaffected by B status.

Case trace: [l](../../LOGISTICS-ACCEPTANCE-161.md#l).

Apply [L](../../LOGISTICS-ACCEPTANCE-161.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
