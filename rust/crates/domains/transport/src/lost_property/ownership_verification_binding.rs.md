<!-- Transport ownership verification binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns ownership verification binding for Transport `lost_property`. Planned Rust target: `src/lost_property/ownership_verification_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Request authorized issuer's decision; matching descriptions are not proof of claimant eligibility

# Integration

~~~text
authorized claimant, inventory custodian and review owner
   ↓
Transport ownership verification binding contract
   ↓
limited claims and return readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by case ID and link or return receipt sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for case ID, property handle, restricted claimant reference, custody/decision edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Baggage and property privacy. One bag has origin release and missing destination acceptance. Keep transfer pending and do not report it delivered. A later claimant matching the description without qualified ownership or a different Book cannot retrieve restricted imagery or release an item. Check the ownership verification binding boundary against the named owner proof.
