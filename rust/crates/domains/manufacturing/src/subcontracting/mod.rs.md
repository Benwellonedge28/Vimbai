<!-- Src Subcontracting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `closure.rs`, `contract_reference.rs`, `contractor_reference.rs`, `cost_reference.rs`, `external_consumption.rs`, `external_custody.rs`, `external_operation.rs`, `material_dispatch.rs`, `output_receipt.rs`, `procurement_reference.rs`, `progress_evidence.rs`, `quality_acceptance.rs`, `reconciliation.rs`. The pinned owner design declares `src/subcontracting/mod.rs` at line 1452.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `closure.rs`, `contract_reference.rs`, `contractor_reference.rs`, `cost_reference.rs`, `external_consumption.rs`, `external_custody.rs`, `external_operation.rs`, `material_dispatch.rs`, `output_receipt.rs`, `procurement_reference.rs`, `progress_evidence.rs`, `quality_acceptance.rs`, `reconciliation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `closure.rs`, `contract_reference.rs`, `contractor_reference.rs`, `cost_reference.rs`, `external_consumption.rs`, `external_custody.rs`, `external_operation.rs`, `material_dispatch.rs`, `output_receipt.rs`, `procurement_reference.rs`, `progress_evidence.rs`, `quality_acceptance.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved civilian provider agreements and custody evidence
   ↓
Src Subcontracting interface composition
   ↓
qualified Manufacturing coordination
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by subcontract scope, line and receipt revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for provider/contract and work revision, exact accepted units and source receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Subcontractor chain. Send eight units for a qualified civilian work order; contractor confirms six, two unmatched. Receive verified output evidence for four and accept three; carry unresolved differences and independent invoice/cost/settlement references without assumption of payment. For this module, compare closure over `closure.rs`, `contract_reference.rs`, `contractor_reference.rs`, `cost_reference.rs`, `external_consumption.rs`, `external_custody.rs`, `external_operation.rs`, `material_dispatch.rs`, `output_receipt.rs`, `procurement_reference.rs`, `progress_evidence.rs`, `quality_acceptance.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
