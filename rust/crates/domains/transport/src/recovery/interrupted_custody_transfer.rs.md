<!-- Transport interrupted custody transfer contract; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted custody transfer for Transport `recovery`. Planned Rust target: `src/recovery/interrupted_custody_transfer.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Resolve each portion by original waybill/operation and accepted owner state, no renewed effect.

# Integration

~~~text
approved checkpoint and authoritative owner receipts
   ↓
Transport interrupted custody transfer contract
   ↓
Transport recovery and resumed writers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by durable owner commit order and scoped original identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original operation ID, durability proof, checkpoint and writer epoch. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Offline replay after revocation.** Queue provisional freight handover/ticket action, revoke the device grant before it reconnects, then sync and replay. Preserve locally authorized history according to policy, reject unqualified mutation, and do not mark accepted business action. For a different operation with a lost reply after durable effect, recover original operation outcome without duplicating it. Verify the interrupted custody transfer result tracks its own scoped evidence; an unavailable owner result stays unresolved.
