<!-- Transport network stops scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns stops response projection and explicit completeness. The pinned owner design declares `src/endpoints/transport/network/stops.rs` at line 2083.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep stable stop identity distinct from display label and route revision.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Transport network stops scoped read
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

**Proposed; NotRun.** Two stops named Central with different route IDs cannot be merged.
