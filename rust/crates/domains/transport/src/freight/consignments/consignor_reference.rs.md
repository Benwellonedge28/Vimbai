<!-- Transport consignor reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns consignor reference for Transport `freight/consignments`. Planned Rust target: `src/freight/consignments/consignor_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Record originating role and authorization source; no assumption of title or legal ownership.

# Integration

~~~text
approved consignment and carriage evidence
   ↓
Transport consignor reference contract
   ↓
freight tracking and Logistics
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by shipment, line and committed receipt sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for shipment, consignment, line, quantity/unit, event kind and source revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Partial custody.** Announce ten units, collect eight and offer seven for handoff. The receiving custodian accepts six and rejects one. Keep exactly six with the new custodian and two with the original custodian; identify two uncollected. Missing matching acceptance must not move any affected unit. Verify the consignor reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
