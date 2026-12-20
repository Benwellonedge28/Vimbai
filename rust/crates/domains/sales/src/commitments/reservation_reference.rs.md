<!-- Sales reservation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns reservation reference for Sales `commitments`. Planned Rust target: `src/commitments/reservation_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution or stock/financial effects.

# Invariants

Match authoritative reservation to commitment line/revision; unrelated receipt cannot prove reserved

# Integration

~~~text
authorized agreement/order acceptance and owner responses
   ↓
Sales reservation reference contract
   ↓
Sales remaining obligations
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by line ID and accepted effect sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for commitment and line revision, accepted/released/outstanding units and reference. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Last unit and outcome uncertainty. Race two orders for one qualified inventory unit. At most one accepts the stock reservation. A timeout of the winning operation must be resolved under its original scope before attempting new writes. Rejected order remains a distinct commercial outcome. Check the reservation reference boundary against the named owner proof.
