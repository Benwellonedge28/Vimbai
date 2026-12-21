# Ownership

This file owns the allocation contract for Logistics `logistics_orders`. The planned target `src/logistics_orders/allocation.rs` appears in the [pinned master](../../LOGISTICS-DESIGN.md) at pinned source line 689.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Carry allocation with exact qualified currency/units, calculation basis and owner edition. Unknown or incompatible basis cannot be interpreted as an observed zero.

Preserve approved quantity, allocated amount and unassigned residual in exact units.

# Integration

```text
qualified request, carrier and location references
   ↓
allocation
   ↓
shipment coordination and scoped service plan
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible allocation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approved order 12 boxes allocates 7 and 3 to different destinations. Retain explicit remainder 2 and prevent repeat draft from allocating again.

Original acceptance context: Apply [K](../../LOGISTICS-ACCEPTANCE-161.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
