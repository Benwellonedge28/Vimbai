<!-- Manufacturing picking request contract; planned design only, no implementation claimed. -->

# Ownership

This file owns picking request for Manufacturing `materials`. Planned Rust target: `src/materials/picking_request.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Send stock owner exact ordinary item/quantity and original scope without physical instructions or stock claim.

# Integration

~~~text
qualified Inventory and ordinary product records
   ↓
Manufacturing picking request contract
   ↓
work consumption and reconciliation records
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by job, lot and committed issue identifier. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for material scope, lot, exact typed units and receipt type. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Inventory stages.** With 12 approved ordinary input units, 10 independently issued and eight qualified consumed, show issued ten and consumed eight, not twelve. Retain two issued unused until a qualified disposition arrives. For seven qualified outputs with five independently received into stock, report five in stock, two pending. Verify the picking request result tracks its own scoped evidence; an unavailable owner result stays unresolved.
