<!-- Transport completed fulfilment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns completed fulfilment for Transport `services/fulfilment`. Planned Rust target: `src/services/fulfilment/completed_fulfilment.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Require accepted occurrence evidence for full obligation; never infer delivery, revenue or posting from completed status alone.

# Integration

~~~text
approved schedule, demand and owner acknowledgments
   ↓
Transport completed fulfilment contract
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

**Proposed; NotRun.** **Planned service and partial completion.** Publish one service occurrence and accept evidence for 7 of 10 requested units. Keep 3 outstanding, retain completed units through a later cancellation and leave billing, settlement and posting unknown absent their independent receipts. Verify the completed fulfilment result tracks its own scoped evidence; an unavailable owner result stays unresolved.
