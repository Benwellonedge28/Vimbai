<!-- Transport vehicle assignment conflict contract; planned design only, no implementation claimed. -->

# Ownership

This file owns vehicle assignment conflict for Transport `concurrency`. Planned Rust target: `src/concurrency/vehicle_assignment_conflict.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Prevent overlapping exclusive vehicle assignments at commit and require current eligibility for reschedule.

# Integration

~~~text
qualified writers and storage owner
   ↓
Transport vehicle assignment conflict contract
   ↓
reservation and assignment authorities
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by accepted commit order per resource, never network arrival. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scoped resource, expected revision, writer epoch, interval and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Dispatch and concurrent assignment.** Race two authorized dispatch requests on one exclusive vehicle and driver at overlapping times. Only one can commit; the loser retains conflict evidence. A stale restarted writer cannot commit after its epoch is fenced; a manual dispatch must not bypass the same rules. Verify the vehicle assignment conflict result tracks its own scoped evidence; an unavailable owner result stays unresolved.
