<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `evidence_reconstruction.rs`, `fulfilment_recovery.rs`, `invoice_outcome_recovery.rs`, `operation_recovery.rs`, `pending_order_recovery.rs`, `projection_reconstruction.rs`, `recognition_outcome_recovery.rs`, `recovery_plan.rs`, `reservation_recovery.rs`, `return_recovery.rs`, `settlement_outcome_recovery.rs`, `verification.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2546.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `evidence_reconstruction.rs`, `fulfilment_recovery.rs`, `invoice_outcome_recovery.rs`, `operation_recovery.rs`, `pending_order_recovery.rs`, `projection_reconstruction.rs`, `recognition_outcome_recovery.rs`, `recovery_plan.rs`, `reservation_recovery.rs`, `return_recovery.rs`, `settlement_outcome_recovery.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `evidence_reconstruction.rs`, `fulfilment_recovery.rs`, `invoice_outcome_recovery.rs`, `operation_recovery.rs`, `pending_order_recovery.rs`, `projection_reconstruction.rs`, `recognition_outcome_recovery.rs`, `recovery_plan.rs`, `reservation_recovery.rs`, `return_recovery.rs`, `settlement_outcome_recovery.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified scoped checkpoint and durable owner records
   ↓
Src Recovery interface composition
   ↓
resumed Sales writer, adapters and readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original operation and trusted commit sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original operation, actor scope, edition and independent owner effects. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Interrupted checkout across owners. Inject crash after Inventory reservation and before qualified invoice result. Recovery uses one original operation with separate owner outcomes; no new stock movement, invoice, payment or journal is fabricated. A reversal needs independent owner approval/evidence. For this module, compare closure over `evidence_reconstruction.rs`, `fulfilment_recovery.rs`, `invoice_outcome_recovery.rs`, `operation_recovery.rs`, `pending_order_recovery.rs`, `projection_reconstruction.rs`, `recognition_outcome_recovery.rs`, `recovery_plan.rs`, `reservation_recovery.rs`, `return_recovery.rs`, `settlement_outcome_recovery.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
