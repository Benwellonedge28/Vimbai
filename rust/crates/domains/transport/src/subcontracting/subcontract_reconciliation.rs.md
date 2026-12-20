<!-- Transport subcontract reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns subcontract reconciliation for Transport `subcontracting`. Planned Rust target: `src/subcontracting/subcontract_reconciliation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Keep acceptance, custody, bill, settlement and posted evidence separate by qualifying source ID.

# Integration

~~~text
approved parties, carrier replies and qualified service evidence
   ↓
Transport subcontract reconciliation contract
   ↓
contract oversight and operational reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by agreement, obligation and durable result. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for agreement and obligation edition, party, acceptance class, observed service and receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Assignment to closure.** A carrier accepts seven of ten requested units and provides competent proof for five. Keep two accepted but unfulfilled and three not accepted. For rental return or charter completion, retain earlier condition/usage evidence and recognize no payment from the status. Verify the subcontract reconciliation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
