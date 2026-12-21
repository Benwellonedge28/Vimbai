<!-- Nonprofit programmes scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns programmes response projection and explicit completeness. The pinned owner design declares `src/endpoints/nonprofit/programmes.rs` at line 2242.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Bind a programme read to its declared lifecycle and approved budget version.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Nonprofit programmes scoped read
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

**Proposed; NotRun.** A draft revision enlarges the budget; the approved programme display stays on the prior edition.
