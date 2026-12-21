<!-- Src Operators Relationships composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `carrier_reference.rs`, `contractor_reference.rs`, `cooperative_reference.rs`, `federated_operator_reference.rs`, `subcontractor_reference.rs`. The pinned owner design declares `src/operators/relationships/mod.rs` at line 493.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `carrier_reference.rs`, `contractor_reference.rs`, `cooperative_reference.rs`, `federated_operator_reference.rs`, `subcontractor_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Preserve child authority for `carrier_reference.rs`, `contractor_reference.rs`, `cooperative_reference.rs`, `federated_operator_reference.rs`, `subcontractor_reference.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
Book and operating authority owners
   ↓
Src Operators Relationships composition contract
   ↓
operator registry and dispatch eligibility
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operator ID and effective revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for operator ID, Book, lifecycle revision, authority kind and validity. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Operator authority and Book scope.** Register one operator under each of Personal, Household, Community, Hustle, Sole Trader and Company with explicit Book grants; the profile alone must confer none. Attempt activation with an expired operating-right record, then provide a qualified current record. Activation must be rejected first; repeat grant lookup at historical dates without restoring revoked access. Independently exercise the boundary with `carrier_reference.rs`, `contractor_reference.rs`, `cooperative_reference.rs`, `federated_operator_reference.rs`, `subcontractor_reference.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
