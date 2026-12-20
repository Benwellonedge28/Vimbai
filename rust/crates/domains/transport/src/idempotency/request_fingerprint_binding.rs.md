<!-- Transport request fingerprint binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns request fingerprint binding for Transport `idempotency`. Planned Rust target: `src/idempotency/request_fingerprint_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Bind established digest of canonical versioned input to operation identity; identity itself is not proof of payload equality.

# Integration

~~~text
authorized clients, writers and downstream receipts
   ↓
Transport request fingerprint binding contract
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

**Proposed; NotRun.** **Unknown reply and replay.** After a durable dispatch allocation, drop the reply and repeat by original operation ID. Recover exactly one qualified allocation without rerunning the mutation. Same ID with modified fields conflicts; same receipt in a different Book fails scope. Sync acceptance is not proof of dispatch. Verify the request fingerprint binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
