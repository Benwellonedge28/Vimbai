<!-- Transport passenger count validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns passenger count validation for Transport `passengers/validation`. Planned Rust target: `src/passengers/validation/passenger_count_validation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Reject reductions below qualified boarded count and distinguish anonymous event repetition from distinct observations.

# Integration

~~~text
approved capacity, authorized passenger records and verified movement evidence
   ↓
Transport passenger count validation contract
   ↓
passenger and manifest readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by leg occurrence, qualified event ID and source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for leg ID, passenger handle, occurrence, quantity, movement kind and evidence status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Boarding is not ticket validation.** For a four-person group with three qualified boarding events and one unknown scan, publish three boarded and one unresolved. Replaying one event changes no count; a separate authorized alighting for one passenger affects only their active leg. Verify the passenger count validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
