<!-- Src Resilience composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resilience module surface and declared child composition, including `compensation_request.rs`, `degraded_operation.rs`, `dependency_failure.rs`, `failure_classification.rs`, `failure_isolation.rs`, `indeterminate_outcome.rs`, `interrupted_checkout.rs`, `interrupted_fulfilment.rs`, `interrupted_invoicing.rs`, `interrupted_order.rs`, `interrupted_recognition.rs`, `interrupted_reservation.rs`, `interrupted_return.rs`, `retry_contract.rs`. The pinned owner design declares `src/resilience/mod.rs` at line 2525.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `compensation_request.rs`, `degraded_operation.rs`, `dependency_failure.rs`, `failure_classification.rs`, `failure_isolation.rs`, `indeterminate_outcome.rs`, `interrupted_checkout.rs`, `interrupted_fulfilment.rs`, `interrupted_invoicing.rs`, `interrupted_order.rs`, `interrupted_recognition.rs`, `interrupted_reservation.rs`, `interrupted_return.rs`, `retry_contract.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `compensation_request.rs`, `degraded_operation.rs`, `dependency_failure.rs`, `failure_classification.rs`, `failure_isolation.rs`, `indeterminate_outcome.rs`, `interrupted_checkout.rs`, `interrupted_fulfilment.rs`, `interrupted_invoicing.rs`, `interrupted_order.rs`, `interrupted_recognition.rs`, `interrupted_reservation.rs`, `interrupted_return.rs`, `retry_contract.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified health, scoped command and interrupted evidence
   ↓
Src Resilience composition boundary
   ↓
Sales adapters and repair/read paths
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original request and qualified outcome revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for stage, original operation, failure class and safe next action. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Interrupted checkout across owners. Inject crash after Inventory reservation and before qualified invoice result. Recovery uses one original operation with separate owner outcomes; no new stock movement, invoice, payment or journal is fabricated. A reversal needs independent owner approval/evidence. Exercise the composition with the verified neighboring interfaces `compensation_request.rs`, `degraded_operation.rs`, `dependency_failure.rs`, `failure_classification.rs`, `failure_isolation.rs`, `indeterminate_outcome.rs`, `interrupted_checkout.rs`, `interrupted_fulfilment.rs`, `interrupted_invoicing.rs`, `interrupted_order.rs`, `interrupted_recognition.rs`, `interrupted_reservation.rs`, `interrupted_return.rs`, `retry_contract.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
