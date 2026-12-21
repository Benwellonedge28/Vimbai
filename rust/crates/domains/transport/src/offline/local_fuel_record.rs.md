<!-- Transport local fuel record contract; planned design only, no implementation claimed. -->

# Ownership

This file owns local fuel record for Transport `offline`. Planned Rust target: `src/offline/local_fuel_record.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Save provisional exact unit/value and occurrence; no stock change or payment on save

# Integration

~~~text
authorized device and versioned local snapshot
   ↓
Transport local fuel record contract
   ↓
qualified Transport and Offline Sync ports
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by original operation ID and authority commit sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for device epoch, operation, provisional state, input edition and owner outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Offline replay after revocation. Queue provisional freight handover/ticket action, revoke the device grant before it reconnects, then sync and replay. Preserve locally authorized history according to policy, reject unqualified mutation, and do not mark accepted business action. For a different operation with a lost reply after durable effect, recover original operation outcome without duplicating it. Check the local fuel record boundary against the named owner proof.
