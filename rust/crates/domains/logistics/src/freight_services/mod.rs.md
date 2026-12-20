<!-- Src Freight Services interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `service_acceptance.rs`, `service_completion.rs`, `service_contract_reference.rs`, `service_execution_evidence.rs`, `service_lane.rs`, `service_quote_reference.rs`, `service_reference.rs`, `service_requirement.rs`, `service_restrictions.rs`, `service_schedule.rs`. The pinned owner design declares `src/freight_services/mod.rs` at line 1353.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep logistics order, physical shipment, carriage-provider acceptance and durable stock effects distinct. Record supported civilian service scope only; a carrier/profile reference does not control fleets, grant route access, select live carriers automatically or execute shipment. Expose the mapped child interfaces: `service_acceptance.rs`, `service_completion.rs`, `service_contract_reference.rs`, `service_execution_evidence.rs`, `service_lane.rs`, `service_quote_reference.rs`, `service_reference.rs`, `service_requirement.rs`, `service_restrictions.rs`, `service_schedule.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `service_acceptance.rs`, `service_completion.rs`, `service_contract_reference.rs`, `service_execution_evidence.rs`, `service_lane.rs`, `service_quote_reference.rs`, `service_reference.rs`, `service_requirement.rs`, `service_restrictions.rs`, `service_schedule.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified request, carrier and location references
   ↓
Src Freight Services interface composition
   ↓
shipment coordination and scoped service plan
~~~

# Scalability

No semantic limit is imposed on eligible freight services module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CarrierUnqualified`, `LocationUnresolved`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OrderId`, `ConsignmentId`, `CarrierRef`, `LocationId`, `BookScope`, `PlanEdition`, `ServiceWindow`, `EligibilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An accepted Logistics consignment stores one scoped service request. Without Transport carrier confirmation, there is no verified trip or pickup state. For this module, compare closure over `service_acceptance.rs`, `service_completion.rs`, `service_contract_reference.rs`, `service_execution_evidence.rs`, `service_lane.rs`, `service_quote_reference.rs`, `service_reference.rs`, `service_requirement.rs`, `service_restrictions.rs`, `service_schedule.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
