<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 420.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Keep the previously verified interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified civilian manufacturing context and source facts
   ↓
Src Foundation composition boundary
   ↓
shared Manufacturing ports
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope and owner-qualified sequence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for typed IDs, units, timing, evidence kind and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Scope and current approval. Plan an ordinary civilian household goods job under explicitly granted Book and site. After approval for V1 change scope to V2 and attempt release using V1; deny without starting work, stock effects or reviving revoked rights. Exercise Personal, Household, Community, Hustle, Sole Trader and Company through same explicit authorities. Exercise the composition with the verified neighboring interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `lifecycle.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
