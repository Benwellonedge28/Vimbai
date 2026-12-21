<!-- Manufacturing procurement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns procurement reference for Manufacturing `subcontracting`. Planned Rust target: `src/subcontracting/procurement_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Link qualified order, supplier and scope without creating approval or bill

# Integration

~~~text
approved civilian provider agreements and custody evidence
   ↓
Manufacturing procurement reference contract
   ↓
qualified Manufacturing coordination
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by subcontract scope, line and receipt revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for provider/contract and work revision, exact accepted units and source receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Subcontractor chain. Send eight units for a qualified civilian work order; contractor confirms six, two unmatched. Receive verified output evidence for four and accept three; carry unresolved differences and independent invoice/cost/settlement references without assumption of payment. Check the procurement reference boundary against the named owner proof.
