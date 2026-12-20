<!-- Src Modes interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capability_registry.rs`, `mode_configuration.rs`, `mode_constraints.rs`, `mode_definition.rs`, `mode_registry.rs`, `validation/mod.rs`. The pinned owner design declares `src/modes/mod.rs` at line 517.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `capability_registry.rs`, `carriage`, `mode_configuration.rs`, `mode_constraints.rs`, `mode_definition.rs`, `mode_registry.rs`, `movement`, `validation`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `capability_registry.rs`, `mode_configuration.rs`, `mode_constraints.rs`, `mode_definition.rs`, `mode_registry.rs`, `validation/mod.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved profile/configuration owner
   ↓
Src Modes interface composition
   ↓
service planner and validator
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by mode ID, effective time and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for mode ID, configuration edition, capability and constraint status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Unknown capability and unsupported configuration. Define a civilian service requiring an approved accessibility capability. Give the resource an unknown, then an incompatible, then a qualified supported result. Only the third can feed a candidate; none creates a booking. Reject unknown mandatory schema majors and mixed-unit capacity without a qualified conversion. For this module, compare closure over `capability_registry.rs`, `mode_configuration.rs`, `mode_constraints.rs`, `mode_definition.rs`, `mode_registry.rs`, `validation/mod.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
