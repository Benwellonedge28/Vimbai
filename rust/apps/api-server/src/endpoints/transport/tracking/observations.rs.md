<!-- Transport tracking observations scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns observations response projection and explicit completeness. The pinned owner design declares `src/endpoints/transport/tracking/observations.rs` at line 2135.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Use only synthetic location IDs; preserve observation time separately from display refresh.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Transport tracking observations scoped read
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

**Proposed; NotRun.** A stale sample and newer display refresh do not become a newer observation.
