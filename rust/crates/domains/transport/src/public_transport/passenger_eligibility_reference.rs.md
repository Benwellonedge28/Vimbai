<!-- Transport passenger eligibility reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns passenger eligibility reference for Transport `public_transport`. Planned Rust target: `src/public_transport/passenger_eligibility_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Use qualified eligibility edition and limited purpose; absent proof is unknown, not entitlement.

# Integration

~~~text
qualified public service and agreement sources
   ↓
Transport passenger eligibility reference contract
   ↓
subsidy/obligation reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by agreement, period, service occurrence and receipt. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for agreement revision, qualifying facts, period, scope and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Subsidy and independent receipts.** An agreement permits 10 candidate rides, of which 7 carry qualified service evidence and 5 carry qualified eligibility. If the sets intersect in 4 rides, claim input holds 4, not 5 or 7. A claim acknowledgment contributes no settlement or posted amount. Verify the passenger eligibility reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
