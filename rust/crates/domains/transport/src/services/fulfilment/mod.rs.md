<!-- Src Services Fulfilment composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src services fulfilment module surface and declared child composition, including `completed_fulfilment.rs`, `failed_fulfilment.rs`, `fulfilment_plan.rs`, `partial_fulfilment.rs`. The pinned owner design declares `src/services/fulfilment/mod.rs` at line 610.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `completed_fulfilment.rs`, `failed_fulfilment.rs`, `fulfilment_plan.rs`, `partial_fulfilment.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `completed_fulfilment.rs`, `failed_fulfilment.rs`, `fulfilment_plan.rs`, `partial_fulfilment.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved schedule, demand and owner acknowledgments
   ↓
Src Services Fulfilment composition boundary
   ↓
trip planning and fulfilment readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by service occurrence, operation ID and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for service ID, occurrence, source revision and fulfilment kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Planned service and partial completion. Publish one service occurrence and accept evidence for 7 of 10 requested units. Keep 3 outstanding, retain completed units through a later cancellation and leave billing, settlement and posting unknown absent their independent receipts. Exercise the composition with the verified neighboring interfaces `completed_fulfilment.rs`, `failed_fulfilment.rs`, `fulfilment_plan.rs`, `partial_fulfilment.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
