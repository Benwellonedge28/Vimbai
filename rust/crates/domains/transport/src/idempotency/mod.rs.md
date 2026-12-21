<!-- Src Idempotency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conflicting_request.rs`, `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_identity.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs`. The pinned owner design declares `src/idempotency/mod.rs` at line 2629.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `conflicting_request.rs`, `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_identity.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `conflicting_request.rs`, `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_identity.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized clients, writers and downstream receipts
   ↓
Src Idempotency interface composition
   ↓
retry, recovery and receipt readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped operation ID and durable source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scoped operation ID, canonical request edition, receipt kind and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Unknown reply and replay. After a durable dispatch allocation, drop the reply and repeat by original operation ID. Recover exactly one qualified allocation without rerunning the mutation. Same ID with modified fields conflicts; same receipt in a different Book fails scope. Sync acceptance is not proof of dispatch. For this module, compare closure over `conflicting_request.rs`, `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_identity.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
