<!-- Environmental resource consumption scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns resource consumption response projection and explicit completeness. The pinned owner design declares `src/endpoints/environmental/resource_consumption.rs` at line 2223.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Preserve resource type, measurement unit and interval when projecting consumption.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Environmental resource consumption scoped read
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

**Proposed; NotRun.** Ten litres and ten kilowatt-hours appear as separate measures, not twenty untyped units.
