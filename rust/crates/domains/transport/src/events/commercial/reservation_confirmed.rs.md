<!-- Transport reservation confirmed contract; planned design only, no implementation claimed. -->

# Ownership

This file owns reservation confirmed for Transport `events/commercial`. Planned Rust target: `src/events/commercial/reservation_confirmed.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Emit only linked durable capacity and reservation outcome, not requested or provisional state.

# Integration

~~~text
committed Transport facts and owner receipts
   ↓
Transport reservation confirmed contract
   ↓
authorized event consumers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by aggregate revision and qualified event ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for event kind, scope, stable event and fact revision, outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Committed event versus delivery.** Commit one reservation, restart before outbox send, and replay delivery. Exactly one business reservation exists and consumers deduplicate by committed event ID. A publisher acknowledgment proves neither consumer action nor posted revenue. Verify the reservation confirmed result tracks its own scoped evidence; an unavailable owner result stays unresolved.
