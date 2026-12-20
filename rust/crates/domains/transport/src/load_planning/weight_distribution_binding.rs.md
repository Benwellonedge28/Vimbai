<!-- Transport weight distribution binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns weight distribution binding for Transport `load_planning`. Planned Rust target: `src/load_planning/weight_distribution_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Reference independently qualified civilian load evaluation, not numeric engineering rules or equipment instructions.

# Integration

~~~text
approved civilian resource and cargo administrative records
   ↓
Transport weight distribution binding contract
   ↓
allocation review readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by load proposal, line and approval edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for load proposal revision, administrative allocation refs, qualified checks and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **No implicit load clearance.** Record a civilian allocation candidate with an expired or missing qualified cargo compatibility reference. Return unresolved and no approved allocation. A current qualified acceptance may permit bookkeeping only, not physical movement or cargo handling. Verify the weight distribution binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
