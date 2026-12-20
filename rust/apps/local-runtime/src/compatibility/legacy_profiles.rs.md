<!-- Compatibility legacy profiles scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy profiles response projection and explicit completeness. The pinned owner design declares `src/compatibility/legacy_profiles.rs` at line 1734.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Use a pinned alias table without conflating absent aliases and equivalence.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Compatibility legacy profiles scoped read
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

**Proposed; NotRun.** Known old label A maps to profile R; unknown label B does not fall back to R.
