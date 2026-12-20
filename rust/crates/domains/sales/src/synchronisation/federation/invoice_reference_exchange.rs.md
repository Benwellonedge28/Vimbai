<!-- Sales invoice reference exchange contract; planned design only, no implementation claimed. -->

# Ownership

This file owns invoice reference exchange for Sales `synchronisation/federation`. Planned Rust target: `src/synchronisation/federation/invoice_reference_exchange.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Share only approved invoice reference and independent receipt kind, no details beyond field mask

# Integration

~~~text
authorized snapshots, original provisional operations and receipts
   ↓
Sales invoice reference exchange contract
   ↓
qualified Sales state writer and offline client
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by dependency order plus committed owner sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for source, operation ID, revision, writer scope and independent outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Offline save and current authority. Capture authorized provisional sale then revoke device before reconnect. Sync acceptance does not permit protected mutation. Preserve eligible local history without counting sale as posted; compare fresh owner result under original operation on authorized replay. Exercise the archived invoice reference exchange invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
