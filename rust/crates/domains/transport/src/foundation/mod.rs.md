<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `measurement_binding.rs`, `operational_context.rs`, `provenance.rs`, `revision.rs`, `temporal_context.rs`, `transport_scope.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 440.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `measurement_binding.rs`, `operational_context.rs`, `provenance.rs`, `revision.rs`, `temporal_context.rs`, `transport_scope.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `measurement_binding.rs`, `operational_context.rs`, `provenance.rs`, `revision.rs`, `temporal_context.rs`, `transport_scope.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authenticated caller and qualified owner references
   ↓
Src Foundation composition boundary
   ↓
Transport domain ports
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, aggregate ID, revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, stable ID, revision, effective time and provenance. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Operator authority and Book scope. Register one operator under each of Personal, Household, Community, Hustle, Sole Trader and Company with explicit Book grants; the profile alone must confer none. Attempt activation with an expired operating-right record, then provide a qualified current record. Activation must be rejected first; repeat grant lookup at historical dates without restoring revoked access. Exercise the composition with the verified neighboring interfaces `effective_period.rs`, `identifiers.rs`, `invariants.rs`, `measurement_binding.rs`, `operational_context.rs`, `provenance.rs`, `revision.rs`, `temporal_context.rs`, `transport_scope.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
