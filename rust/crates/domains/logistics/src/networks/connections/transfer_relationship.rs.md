<!-- Logistics transfer relationship contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the transfer relationship contract for Logistics `networks/connections`. The planned target `src/networks/connections/transfer_relationship.rs` appears in the pinned master at source line 587.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Attach transfer relationship to the exact named networks / connections boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified request, carrier and location references
   ↓
Logistics transfer relationship contract
   ↓
shipment coordination and scoped service plan
~~~

# Scalability

No semantic limit is imposed on eligible transfer relationship work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An accepted Logistics consignment stores one scoped service request. Without Transport carrier confirmation, there is no verified trip or pickup state. Verify the transfer relationship result tracks its own scoped evidence; an unavailable owner result stays unresolved.
