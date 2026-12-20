<!-- Transport carrier capability reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns carrier capability reference for Transport `subcontracting`. Planned Rust target: `src/subcontracting/carrier_capability_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Bind approved declarations and validity to carrier/mode/scope; no permission inferred

# Integration

~~~text
approved parties, carrier replies and qualified service evidence
   ↓
Transport carrier capability reference contract
   ↓
contract oversight and operational reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by agreement, obligation and durable result. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for agreement and obligation edition, party, acceptance class, observed service and receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Assignment to closure. A carrier accepts seven of ten requested units and provides competent proof for five. Keep two accepted but unfulfilled and three not accepted. For rental return or charter completion, retain earlier condition/usage evidence and recognize no payment from the status. Check the carrier capability reference boundary against the named owner proof.
