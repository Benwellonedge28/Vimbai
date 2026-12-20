<!-- Transport operating authority contract; planned design only, no implementation claimed. -->

# Ownership

This file owns operating authority for Transport `operators`. Planned Rust target: `src/operators/operating_authority.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Track independently issued permit evidence, scope, restrictions and effective interval; service readiness cannot prove legal authority

# Integration

~~~text
Book and operating authority owners
   ↓
Transport operating authority contract
   ↓
operator registry and dispatch eligibility
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by operator ID and effective revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for operator ID, Book, lifecycle revision, authority kind and validity. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Operator authority and Book scope. Register one operator under each of Personal, Household, Community, Hustle, Sole Trader and Company with explicit Book grants; the profile alone must confer none. Attempt activation with an expired operating-right record, then provide a qualified current record. Activation must be rejected first; repeat grant lookup at historical dates without restoring revoked access. Check the operating authority boundary against the named owner proof.
