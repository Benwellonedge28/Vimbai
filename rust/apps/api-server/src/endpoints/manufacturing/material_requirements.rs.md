<!-- Manufacturing material requirements scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns material requirements response projection and explicit completeness. The pinned owner design declares `src/endpoints/manufacturing/material_requirements.rs` at line 2046.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A planned material shortfall is derived from the requested run and versioned quantities only.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Manufacturing material requirements scoped read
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

**Proposed; NotRun.** Plan needs 25 and has 20 units available at its cut; show 5 outstanding, not 5 issued.
