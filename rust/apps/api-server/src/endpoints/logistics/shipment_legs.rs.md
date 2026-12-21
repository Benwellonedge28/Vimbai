<!-- Logistics shipment legs scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns shipment legs response projection and explicit completeness. The pinned owner design declares `src/endpoints/logistics/shipment_legs.rs` at line 2158.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Determine leg ordering using the shipment's ordered identifiers and retain genuine gaps.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Logistics shipment legs scoped read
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

**Proposed; NotRun.** A shipment has confirmed legs one and three only; show missing leg two rather than renumbering.
