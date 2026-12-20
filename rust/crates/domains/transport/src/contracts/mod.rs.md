<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `capacity_contract.rs`, `commands.rs`, `integration_contract.rs`, `operation_receipt.rs`, `operational_event.rs`, `queries.rs`, `repository.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 452.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `authority_contract.rs`, `capacity_contract.rs`, `commands.rs`, `integration_contract.rs`, `operation_receipt.rs`, `operational_event.rs`, `queries.rs`, `repository.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `capacity_contract.rs`, `commands.rs`, `integration_contract.rs`, `operation_receipt.rs`, `operational_event.rs`, `queries.rs`, `repository.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized command producers and domain owner ports
   ↓
Src Contracts composition boundary
   ↓
scoped Transport adapters and stable read consumers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, operation ID and committed revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, operation ID, expected revision, evidence kind, schema and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Unknown after commit. Drop an adapter reply after one durable custody or redemption mutation. Resolve using the original operation ID and request revision; an ingest acknowledgment is not proof. Reject same ID plus changed quantity and cross-scope reads without redispatch. Exercise the composition with the verified neighboring interfaces `capacity_contract.rs`, `commands.rs`, `integration_contract.rs`, `operation_receipt.rs`, `operational_event.rs`, `queries.rs`, `repository.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
