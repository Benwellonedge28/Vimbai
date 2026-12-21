<!-- Cargo cold chain interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped cargo cold chain public surface, including condition_assessment.rs, excursion_record.rs, excursion_resolution.rs, temperature_observation.rs, temperature_requirement.rs. The pinned owner design declares `src/cargo/cold_chain/mod.rs` at line 1322.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `condition_assessment.rs`, `excursion_record.rs`, `excursion_resolution.rs`, `temperature_observation.rs`, `temperature_requirement.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

# Integration

~~~text
consignor and qualified cargo evidence owners
   ↓
Cargo cold chain interface boundary
   ↓
shipment and custody readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, line ID and qualified revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for cargo line ID, class edition, quantity/unit, condition and accepted disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Partial custody. Announce ten units, collect eight and offer seven for handoff. The receiving custodian accepts six and rejects one. Keep exactly six with the new custodian and two with the original custodian; identify two uncollected. Missing matching acceptance must not move any affected unit. For cargo cold chain, use the following isolated fixture assertion: Import the named documented public surface for condition_assessment.rs, excursion_record.rs, excursion_resolution.rs, temperature_observation.rs, temperature_requirement.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
