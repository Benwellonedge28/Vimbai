<!-- Transport infrastructure availability contract; planned design only, no implementation claimed. -->

# Ownership

This file owns infrastructure availability for Transport `infrastructure`. Planned Rust target: `src/infrastructure/infrastructure_availability.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Accept owner civil availability declarations by time/scope, not inferred from traffic.

# Integration

~~~text
qualified civil infrastructure and approved authority records
   ↓
Transport infrastructure availability contract
   ↓
allocation and toll-evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by facility, timestamp and source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for facility ID, effective restriction, capacity, exact amount/unit and proof kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Toll reconciliation.** Given proved passage, a USD 2 toll and no qualified settlement receipt, report observed usage and charged amount only. A waived charge needs issued exemption for the same occurrence; payment and posting remain separate. Verify the infrastructure availability result tracks its own scoped evidence; an unavailable owner result stays unresolved.
