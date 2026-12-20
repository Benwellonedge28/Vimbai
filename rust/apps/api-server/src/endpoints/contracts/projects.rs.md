<!-- Contracts projects scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns projects response projection and explicit completeness. The pinned owner design declares `src/endpoints/contracts/projects.rs` at line 2188.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Retain association between a project and agreement without treating the association as authorization.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Contracts projects scoped read
   ↓
API reader and proposed qualification fixture
~~~

# Scalability

Bound response work and retain a scoped continuation when applicable.

# Determinism

Freeze scope, observation cutoff and source edition for the isolated comparison.

# Resource safety

Use local synthetic records and safe Rust; route no writes or external effects.

# Errors

Distinguish unsupported, missing evidence, incomplete, and observed state.

# Serialization

Carry stable scoped references, source edition and explicit result status; preserve exact values when present.

# Testing

**Proposed; NotRun.** A linked project descriptor appears but the agreement is inactive; report the link, not permission to work.
