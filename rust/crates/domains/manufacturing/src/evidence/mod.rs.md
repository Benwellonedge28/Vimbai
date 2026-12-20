<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `approval_evidence.rs`, `correction_evidence.rs`, `evidence_reference.rs`, `external_evidence.rs`, `integrity_reference.rs`, `material_evidence.rs`, `production_evidence.rs`, `provenance.rs`, `quality_evidence.rs`, `resource_evidence.rs`, `verification.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 1987.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Export stable approved interfaces for `approval_evidence.rs`, `correction_evidence.rs`, `evidence_reference.rs`, `external_evidence.rs`, `integrity_reference.rs`, `material_evidence.rs`, `production_evidence.rs`, `provenance.rs`, `quality_evidence.rs`, `resource_evidence.rs`, `verification.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope. Expose each previously verified child interface only in its declared role: `approval_evidence.rs`, `correction_evidence.rs`, `evidence_reference.rs`, `external_evidence.rs`, `integrity_reference.rs`, `material_evidence.rs`, `production_evidence.rs`, `provenance.rs`, `quality_evidence.rs`, `resource_evidence.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified documents and independent issuers
   ↓
Src Evidence module boundary
   ↓
authorization and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by authority namespace and immutable edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque evidence reference, scope, kind, version and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Current independent qualification. Given expired qualification, valid prior revision and a separate current incompatible scope, reject qualified scheduling/release. After a matching current disposition only its approved administrative scope advances. No physical action or settings follow. In a synthetic composition fixture, import each previously qualified child (`approval_evidence.rs`, `correction_evidence.rs`, `evidence_reference.rs`, `external_evidence.rs`, `integrity_reference.rs`, `material_evidence.rs`, `production_evidence.rs`, `provenance.rs`, `quality_evidence.rs`, `resource_evidence.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
