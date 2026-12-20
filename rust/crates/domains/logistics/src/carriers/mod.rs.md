<!-- Carriers; planned design only, no implementation claimed. -->

# Ownership

This file owns the carriers module public surface, including acceptance.rs, allocation.rs, carrier_capability.rs, carrier_reference.rs, insurance_evidence.rs, performance_reference.rs, qualification_evidence.rs, regulatory_evidence.rs. The pinned owner design declares `src/carriers/mod.rs` at line 1281.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Expose the mapped child interfaces: `acceptance.rs`, `allocation.rs`, `carrier_capability.rs`, `carrier_reference.rs`, `insurance_evidence.rs`, `performance_reference.rs`, `qualification_evidence.rs`, `regulatory_evidence.rs`, `selection/`, `service_area.rs`, `service_availability.rs`, `suspension_reference.rs`, `validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
qualified request, carrier and location references
   ↓
Carriers
   ↓
shipment coordination and scoped service plan
~~~

# Scalability

No semantic limit is imposed on eligible carriers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An accepted Logistics consignment stores one scoped service request. Without Transport carrier confirmation, there is no verified trip or pickup state. For carriers, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for acceptance.rs, allocation.rs, carrier_capability.rs, carrier_reference.rs, insurance_evidence.rs, performance_reference.rs, qualification_evidence.rs, regulatory_evidence.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
