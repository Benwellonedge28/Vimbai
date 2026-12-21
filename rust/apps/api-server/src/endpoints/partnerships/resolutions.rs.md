<!-- Partnerships resolutions scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns resolutions response projection and explicit completeness. The pinned owner design declares `src/endpoints/partnerships/resolutions.rs` at line 2268.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A draft resolution does not constitute an adopted decision.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Partnerships resolutions scoped read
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

**Proposed; NotRun.** An adopted v1 and its amended v2 draft have the same reference family but different evidence and states.
