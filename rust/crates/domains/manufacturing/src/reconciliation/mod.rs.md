<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_reconciliation.rs`, `batch_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `material_reconciliation.rs`, `output_reconciliation.rs`, `planned_actual.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `subcontract_reconciliation.rs`, `verification.rs`, `wip_reconciliation.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 2029.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `accounting_reconciliation.rs`, `batch_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `material_reconciliation.rs`, `output_reconciliation.rs`, `planned_actual.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `subcontract_reconciliation.rs`, `verification.rs`, `wip_reconciliation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Expose each previously verified child interface only in its declared role: `accounting_reconciliation.rs`, `batch_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `material_reconciliation.rs`, `output_reconciliation.rs`, `planned_actual.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `subcontract_reconciliation.rs`, `verification.rs`, `wip_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified independent owner outcomes
   ↓
Src Reconciliation module boundary
   ↓
discrepancy or closure review
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by aggregate scope and owner-qualified cutoff. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original scope and IDs, exact typed amounts, receipt kind and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Durable owner handoff. Drop reply after one qualified Inventory or Costing effect, reconcile original operation with owner receipt. Rejected mis-scoped version must not publish or retry effects. Equal quantitative totals with different job/line identifiers remain unresolved. In a synthetic composition fixture, import each previously qualified child (`accounting_reconciliation.rs`, `batch_reconciliation.rs`, `costing_reconciliation.rs`, `discrepancy.rs`, `inventory_reconciliation.rs`, `material_reconciliation.rs`, `output_reconciliation.rs`, `planned_actual.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `subcontract_reconciliation.rs`, `verification.rs`, `wip_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
