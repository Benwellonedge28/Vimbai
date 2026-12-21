<!-- Src Configuration composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src configuration module surface and declared child composition, including `capability_configuration.rs`, `compatibility.rs`, `configuration_revision.rs`, `configuration_schema.rs`, `constraint_configuration.rs`, `validation.rs`. The pinned owner design declares `src/configuration/mod.rs` at line 463.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Export stable approved interfaces for `capability_configuration.rs`, `compatibility.rs`, `configuration_revision.rs`, `configuration_schema.rs`, `constraint_configuration.rs`, `validation.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Keep the previously verified interfaces `capability_configuration.rs`, `compatibility.rs`, `configuration_revision.rs`, `configuration_schema.rs`, `constraint_configuration.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized operator configuration publisher
   ↓
Src Configuration composition boundary
   ↓
Transport feature and policy consumers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, effective start and approved edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for schema edition, applicability, enabled capabilities and effective window. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Unknown capability and unsupported configuration. Define a civilian service requiring an approved accessibility capability. Give the resource an unknown, then an incompatible, then a qualified supported result. Only the third can feed a candidate; none creates a booking. Reject unknown mandatory schema majors and mixed-unit capacity without a qualified conversion. Exercise the composition with the verified neighboring interfaces `capability_configuration.rs`, `compatibility.rs`, `configuration_revision.rs`, `configuration_schema.rs`, `constraint_configuration.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
