<!-- Books capabilities scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns capabilities response projection and explicit completeness. The pinned owner design declares `src/endpoints/books/capabilities.rs` at line 1230.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Configured capability labels do not prove execution or even current provider availability.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Books capabilities scoped read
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

**Proposed; NotRun.** A Book supports offline reads by profile but no checkpoint is available; report declared support and observed unavailable distinctly.
