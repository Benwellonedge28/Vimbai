<!-- Logistics service level reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the service level reference contract for Logistics `service_levels`. The planned target `src/service_levels/service_level_reference.rs` appears in the pinned master at source line 1838.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Keep service level reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence

# Integration

~~~text
qualified request, carrier and location references
   ↓
Logistics service level reference contract
   ↓
shipment coordination and scoped service plan
~~~

# Scalability

No semantic limit is imposed on eligible service level reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: An accepted Logistics consignment stores one scoped service request. Without Transport carrier confirmation, there is no verified trip or pickup state. Check the service level reference boundary against the named owner proof.
