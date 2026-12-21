<!-- Transport single journey contract; planned design only, no implementation claimed. -->

# Ownership

This file owns single journey for Transport `ticketing/entitlements`. Planned Rust target: `src/ticketing/entitlements/single_journey.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Bind use to one qualified journey/leg as defined by product; repeat receipt lookup cannot spend twice

# Integration

~~~text
qualified issuance, redemption and validation authorities
   ↓
Transport single journey contract
   ↓
boarding and entitlement readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by scoped ticket ID, writer epoch and committed revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for ticket ID, product edition, applicable leg, remaining quantity and receipt state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Competing offline use. Two devices record provisional observations of one single-use fare. On reconnect, first qualified durable redemption consumes one unit; competing redemption receives conflict and a repeat of the winning request returns its original receipt. If the issuance was already revoked at the applicable cutoff, neither can be finalized. Check the single journey boundary against the named owner proof.
