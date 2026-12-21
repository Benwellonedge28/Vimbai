<!-- Transport workload verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns workload verification for Transport `workloads`. Planned Rust target: `src/workloads/workload_verification.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Exercise cancellation, queue pressure and resumed committed outputs without duplicate side effects.

# Integration

~~~text
authorized scheduling and resumable job parameters
   ↓
Transport workload verification contract
   ↓
scoped worker and receipt handlers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, durable checkpoint and committed item outcome. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for job, resource budget, stable operation IDs, cursor and effective fence. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Bulk or streaming interruption.** Process batch with one accepted, one rejected and one unknown item; cancel and resume by original item IDs. Do not replay accepted item or mark batch complete while unresolved. Apply bounded outstanding work without adding a business record limit. Verify the workload verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
