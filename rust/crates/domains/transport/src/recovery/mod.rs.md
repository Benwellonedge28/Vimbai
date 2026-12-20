<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capacity_reconciliation.rs`, `interrupted_custody_transfer.rs`, `interrupted_dispatch.rs`, `interrupted_import.rs`, `interrupted_reservation.rs`, `interrupted_ticket_issuance.rs`, `interrupted_trip.rs`, `operational_reconstruction.rs`, `recovery_checkpoint_binding.rs`, `recovery_context.rs`, `recovery_verification.rs`, `resource_reconciliation.rs`, `uncertain_operation.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2755.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `capacity_reconciliation.rs`, `interrupted_custody_transfer.rs`, `interrupted_dispatch.rs`, `interrupted_import.rs`, `interrupted_reservation.rs`, `interrupted_ticket_issuance.rs`, `interrupted_trip.rs`, `operational_reconstruction.rs`, `recovery_checkpoint_binding.rs`, `recovery_context.rs`, `recovery_verification.rs`, `resource_reconciliation.rs`, `uncertain_operation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `capacity_reconciliation.rs`, `interrupted_custody_transfer.rs`, `interrupted_dispatch.rs`, `interrupted_import.rs`, `interrupted_reservation.rs`, `interrupted_ticket_issuance.rs`, `interrupted_trip.rs`, `operational_reconstruction.rs`, `recovery_checkpoint_binding.rs`, `recovery_context.rs`, `recovery_verification.rs`, `resource_reconciliation.rs`, `uncertain_operation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved checkpoint and authoritative owner receipts
   ↓
Src Recovery interface composition
   ↓
Transport recovery and resumed writers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by durable owner commit order and scoped original identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original operation ID, durability proof, checkpoint and writer epoch. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Offline replay after revocation. Queue provisional freight handover/ticket action, revoke the device grant before it reconnects, then sync and replay. Preserve locally authorized history according to policy, reject unqualified mutation, and do not mark accepted business action. For a different operation with a lost reply after durable effect, recover original operation outcome without duplicating it. For this module, compare closure over `capacity_reconciliation.rs`, `interrupted_custody_transfer.rs`, `interrupted_dispatch.rs`, `interrupted_import.rs`, `interrupted_reservation.rs`, `interrupted_ticket_issuance.rs`, `interrupted_trip.rs`, `operational_reconstruction.rs`, `recovery_checkpoint_binding.rs`, `recovery_context.rs`, `recovery_verification.rs`, `resource_reconciliation.rs`, `uncertain_operation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
