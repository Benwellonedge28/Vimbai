<!-- Transport storage verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns storage verification for Transport `storage`. Planned Rust target: `src/storage/storage_verification.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Exercise write barriers, bounded reads and scoped uniqueness against approved backend conformance tests.

# Integration

~~~text
scoped Transport ports and observed owner receipts
   ↓
Transport storage verification contract
   ↓
Transport writer and snapshot consumers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by owner commit sequence and stable key. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for aggregate, scope, expected revision, outcome receipt and checkpoint. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Atomic resource write.** Claim last eligible reservation twice through simultaneous writes at same revision. One reservation and one receipt persist; the loser has conflict and no event. Verify crash before commit leaves no effect and crash after commit allows original-ID resolution. Verify the storage verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
