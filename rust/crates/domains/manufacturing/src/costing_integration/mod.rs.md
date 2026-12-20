<!-- Src Costing Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actual_cost_reference.rs`, `cost_allocation_request.rs`, `cost_centre_reference.rs`, `cost_object_reference.rs`, `energy_cost_evidence.rs`, `labour_cost_evidence.rs`, `machine_cost_evidence.rs`, `material_cost_evidence.rs`, `overhead_driver_evidence.rs`, `production_cost_reference.rs`, `reconciliation.rs`, `rework_cost_evidence.rs`, `settlement_reference.rs`, `standard_cost_reference.rs`, `subcontract_cost_evidence.rs`, `tooling_cost_evidence.rs`, `variance_reference.rs`, `waste_cost_evidence.rs`. The pinned owner design declares `src/costing_integration/mod.rs` at line 1602.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `actual_cost_reference.rs`, `cost_allocation_request.rs`, `cost_centre_reference.rs`, `cost_object_reference.rs`, `energy_cost_evidence.rs`, `labour_cost_evidence.rs`, `machine_cost_evidence.rs`, `material_cost_evidence.rs`, `overhead_driver_evidence.rs`, `production_cost_reference.rs`, `reconciliation.rs`, `rework_cost_evidence.rs`, `settlement_reference.rs`, `standard_cost_reference.rs`, `subcontract_cost_evidence.rs`, `tooling_cost_evidence.rs`, `variance_reference.rs`, `waste_cost_evidence.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `actual_cost_reference.rs`, `cost_allocation_request.rs`, `cost_centre_reference.rs`, `cost_object_reference.rs`, `energy_cost_evidence.rs`, `labour_cost_evidence.rs`, `machine_cost_evidence.rs`, `material_cost_evidence.rs`, `overhead_driver_evidence.rs`, `production_cost_reference.rs`, `reconciliation.rs`, `rework_cost_evidence.rs`, `settlement_reference.rs`, `standard_cost_reference.rs`, `subcontract_cost_evidence.rs`, `tooling_cost_evidence.rs`, `variance_reference.rs`, `waste_cost_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified material/work inputs and Costing receipts
   ↓
Src Costing Integration interface composition
   ↓
cost and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by cost object, accepted line and cutoff. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for job, exact amount/currency, basis and line versus aggregate receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Cost line is not aggregate or posting. Given a qualified cost line, an unrefreshed job total and no posting proof, show a line without qualified total or posted status. Receive qualified aggregate later but keep posted unknown; any separate ledger receipt has to match original operation and exact scope. For this module, compare closure over `actual_cost_reference.rs`, `cost_allocation_request.rs`, `cost_centre_reference.rs`, `cost_object_reference.rs`, `energy_cost_evidence.rs`, `labour_cost_evidence.rs`, `machine_cost_evidence.rs`, `material_cost_evidence.rs`, `overhead_driver_evidence.rs`, `production_cost_reference.rs`, `reconciliation.rs`, `rework_cost_evidence.rs`, `settlement_reference.rs`, `standard_cost_reference.rs`, `subcontract_cost_evidence.rs`, `tooling_cost_evidence.rs`, `variance_reference.rs`, `waste_cost_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
