<!-- Transport passenger reaccommodation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns passenger reaccommodation for Transport `disruptions/response`. Planned Rust target: `src/disruptions/response/passenger_reaccommodation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Link original reservation and authoritative new allocation; existing rights and refunds handled separately.

# Integration

~~~text
authorized civilian service owner and observed trip facts
   ↓
Transport passenger reaccommodation contract
   ↓
recovery planners and scoped notifications
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by occurrence, accepted event sequence and revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for disruption ID, affected service revision, resolution and evidence kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Closure and qualified replacement.** Cancel a future leg under authority and record proposed replacement. Keep passenger rebook and shipment reassign pending until separate accepted allocations. Prior carried/delivered facts stay intact; a queued alert does not prove it reached a recipient. Verify the passenger reaccommodation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
