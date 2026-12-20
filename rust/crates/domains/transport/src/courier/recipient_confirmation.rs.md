<!-- Transport recipient confirmation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns recipient confirmation for Transport `courier`. Planned Rust target: `src/courier/recipient_confirmation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Record purpose-scoped qualified consent/acceptance and document revision; signature reference alone can be unverified.

# Integration

~~~text
approved parcel dispatch and custody evidence
   ↓
Transport recipient confirmation contract
   ↓
parcel journey readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by parcel and immutable attempt sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for parcel ID, occurrence, attempt ID, recipient scope and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Delivery and return receipts.** A planned courier attempt plus photo reference and coordinates is not delivery. A verified recipient accepts three of four parcels; route the fourth to a separately documented redelivery attempt and, if accepted by sender on return, mark returned without creating refund or restock. Verify the recipient confirmation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
