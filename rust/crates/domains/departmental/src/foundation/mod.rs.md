<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 489.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `authority_receipts.rs`, `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope. Keep the previously verified interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized department actors and qualified owner receipts
   ↓
Src Foundation composition boundary
   ↓
Departmental commands and evidence consumers
~~~

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope and accepted operation identity. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, immutable IDs, origin, authority type and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Preserve department ID and recheck scope. Rename a department with active historical reports. Resolve original old-name alias at recorded interval while keeping one canonical ID. A second department with same code in another legal entity remains separate; among six Book contexts profile alone cannot read, mutate or grant membership. Exercise the composition with the verified neighboring interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
