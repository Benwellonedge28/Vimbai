<!-- Transport resource authority binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns resource authority binding for Transport `distributed/coordination`. Planned Rust target: `src/distributed/coordination/resource_authority_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Resolve exactly one eligible writer for resource and action at revision; read paths don't grant writes.

# Integration

~~~text
approved authority and storage owners
   ↓
Transport resource authority binding contract
   ↓
distributed Transport writers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by authoritative monotonic commit order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for resource, expected revision, owner mapping and fence epoch. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Stale writer at commit.** Begin assignment in epoch 7, promote qualified writer to epoch 8 and deliver a buffered epoch 7 write. Reject stale commit without allocating anything. A current approval is bound to exact vehicle, Book and plan revision; changed input must be re-evaluated. Verify the resource authority binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
