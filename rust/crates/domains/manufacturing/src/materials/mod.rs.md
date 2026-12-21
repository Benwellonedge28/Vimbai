<!-- Src Materials interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `availability.rs`, `consumption.rs`, `lot_selection.rs`, `material_shortage.rs`, `picking_request.rs`, `reconciliation.rs`, `reservation_evidence.rs`, `reservation_request.rs`, `return_request.rs`, `serial_reference.rs`, `staging.rs`, `validation.rs`. The pinned owner design declares `src/materials/mod.rs` at line 1129.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `availability.rs`, `backflushing.rs`, `consumption.rs`, `issue_confirmation.rs`, `issue_request.rs`, `lot_selection.rs`, `material_shortage.rs`, `picking_request.rs`, `reconciliation.rs`, `requirements.rs`, `reservation_evidence.rs`, `reservation_request.rs`, `return_request.rs`, `serial_reference.rs`, `staging.rs`, `substitution.rs`, `unused_materials.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Verify the declared composition of these previously qualified child contracts: `availability.rs`, `consumption.rs`, `lot_selection.rs`, `material_shortage.rs`, `picking_request.rs`, `reconciliation.rs`, `reservation_evidence.rs`, `reservation_request.rs`, `return_request.rs`, `serial_reference.rs`, `staging.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Inventory and ordinary product records
   ↓
Src Materials interface composition
   ↓
work consumption and reconciliation records
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by job, lot and committed issue identifier. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for material scope, lot, exact typed units and receipt type. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Inventory stages. With 12 approved ordinary input units, 10 independently issued and eight qualified consumed, show issued ten and consumed eight, not twelve. Retain two issued unused until a qualified disposition arrives. For seven qualified outputs with five independently received into stock, report five in stock, two pending. For this module, compare closure over `availability.rs`, `consumption.rs`, `lot_selection.rs`, `material_shortage.rs`, `picking_request.rs`, `reconciliation.rs`, `reservation_evidence.rs`, `reservation_request.rs`, `return_request.rs`, `serial_reference.rs`, `staging.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
