<!-- Transport inter operator agreement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns inter operator agreement reference for Transport `federation`. Planned Rust target: `src/federation/inter_operator_agreement_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Pin qualified agreement scope and duties; agreement does not grant payments or access by default.

# Integration

~~~text
qualified operator agreements and partner receipts
   ↓
Transport inter operator agreement reference contract
   ↓
inter-operator reconciliation
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation identity and owner response revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for foreign namespace, agreement edition, permission and accepted portions. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Partial cross-operator result.** Release offer for eight cargo units: remote carrier accepts six, rejects one and provides no outcome for one. Preserve prior current custody for the two unaccepted units. Do not treat an integration acknowledgment or commercial settlement status as custody authority. Verify the inter operator agreement reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
