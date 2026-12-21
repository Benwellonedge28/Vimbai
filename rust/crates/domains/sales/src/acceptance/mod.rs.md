<!-- Acceptance interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped acceptance public surface, including acceptance.rs, acceptance_criteria.rs, acceptance_evidence.rs, acceptance_line.rs, conditional_acceptance.rs, correction.rs, full_acceptance.rs, milestone_acceptance.rs, partial_acceptance.rs, rejection.rs. The pinned owner design declares `src/acceptance/mod.rs` at line 1678.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `acceptance.rs`, `acceptance_criteria.rs`, `acceptance_evidence.rs`, `acceptance_line.rs`, `conditional_acceptance.rs`, `correction.rs`, `full_acceptance.rs`, `milestone_acceptance.rs`, `partial_acceptance.rs`, `rejection.rs`, `service_acceptance.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
qualified customer or representative and service evidence
   ↓
Acceptance interface boundary
   ↓
accepted performance readers
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by obligation, line and receipt ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for obligation edition, line, exact units and acceptance kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Shipment, delivery and acceptance. Order ten units; owner proves eight dispatched, seven delivered, six accepted and one refused. Show six accepted and four remaining unless independently released; shipment is not delivery or acceptance. Replaying receipt does not increase any count. For acceptance, use the following isolated fixture assertion: Import the named documented public surface for acceptance.rs, acceptance_criteria.rs, acceptance_evidence.rs, acceptance_line.rs, conditional_acceptance.rs, correction.rs, full_acceptance.rs, milestone_acceptance.rs, partial_acceptance.rs, rejection.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
