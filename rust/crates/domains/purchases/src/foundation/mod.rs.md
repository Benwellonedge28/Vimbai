<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `monetary_references.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 490.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `monetary_references.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `monetary_references.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified purchase command and confirmed evidence authorities
   ↓
Src Foundation composition boundary
   ↓
Purchases ports
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, original operation and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, stable IDs, exact units/currency, expected revision and outcomes. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Supplier identity and Book scope. Give two Books a supplier named Market Supply and the same supplier invoice number from different qualified issuers. The records remain distinct. A profile change from Hustle to Sole Trader in the same Book preserves history without adding authority; a separate Company Book never inherits supplier approval. Exercise the composition with the verified neighboring interfaces `effective_dates.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `monetary_references.rs`, `provenance.rs`, `quantities.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
