<!-- Liabilities provisions scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns provisions response projection and explicit completeness. The pinned owner design declares `src/endpoints/liabilities/provisions.rs` at line 1496.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Separate a modelled provision from a recognized amount.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Liabilities provisions scoped read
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

**Proposed; NotRun.** A model returns 75 with no recognized journal; expose it as a modelled result only.
