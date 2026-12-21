<!-- Src Integration Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src integration contracts module surface and declared child composition, including `accounting.rs`, `assets.rs`, `budgeting.rs`, `catalogue.rs`, `contracts.rs`, `costing.rs`, `inventory.rs`, `logistics.rs`, `multimodal.rs`, `payables.rs`, `procurement.rs`, `taxation.rs`, `treasury.rs`, `workflow.rs`. The pinned owner design declares `src/integration/contracts/mod.rs` at line 2176.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `accounting.rs`, `assets.rs`, `budgeting.rs`, `catalogue.rs`, `contracts.rs`, `costing.rs`, `inventory.rs`, `logistics.rs`, `multimodal.rs`, `payables.rs`, `procurement.rs`, `taxation.rs`, `treasury.rs`, `workflow.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `accounting.rs`, `assets.rs`, `budgeting.rs`, `catalogue.rs`, `contracts.rs`, `costing.rs`, `inventory.rs`, `logistics.rs`, `multimodal.rs`, `payables.rs`, `procurement.rs`, `taxation.rs`, `treasury.rs`, `workflow.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified Purchases facts and independently owned authorities
   ↓
Src Integration Contracts composition boundary
   ↓
approved domain handoff and recovery
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original operation and authority revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for operation, authorized scope/revision, owner receipt type and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Unknown cross-crate outcome and correction. Lose a qualified invoice or stock outcome after durable owner commit. Lookup original operation and confirm if appropriate; no duplicate invoice/stock/ledger. Wrong scope or schema stays blocked. A correction must link original effect and qualified owner revision. Exercise the composition with the verified neighboring interfaces `accounting.rs`, `assets.rs`, `budgeting.rs`, `catalogue.rs`, `contracts.rs`, `costing.rs`, `inventory.rs`, `logistics.rs`, `multimodal.rs`, `payables.rs`, `procurement.rs`, `taxation.rs`, `treasury.rs`, `workflow.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
