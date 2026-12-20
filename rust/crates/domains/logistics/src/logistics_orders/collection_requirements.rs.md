<!-- Collection Requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the collection requirements contract for Logistics `logistics_orders`. The planned target `src/logistics_orders/collection_requirements.rs` is declared in its pinned owner design, line 684.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Record origin scope, requirement edition and admissible interval as proposed collection obligations; no custody pass or dispatch follows merely from publishing those requirements. Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Attach collection requirements to the exact named logistics orders boundary, keeping claimed, accepted and independently verified status separate.

# Integration

~~~text
qualified request, carrier and location references
   ↓
Collection Requirements
   ↓
shipment coordination and scoped service plan
~~~

# Scalability

No semantic limit is imposed on eligible collection requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original suite case: An accepted Logistics consignment stores one scoped service request. Without Transport carrier confirmation, there is no verified trip or pickup state. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Record origin scope, requirement edition and admissible interval as proposed collection obligations; no custody pass or dispatch follows merely from publishing those requirements.
