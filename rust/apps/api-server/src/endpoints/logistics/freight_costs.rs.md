<!-- Logistics freight costs scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns freight costs response projection and explicit completeness. The pinned owner design declares `src/endpoints/logistics/freight_costs.rs` at line 2168.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Differentiate estimated rate, proposed allocation, and owner-confirmed freight expense.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Logistics freight costs scoped read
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

**Proposed; NotRun.** A carrier estimate of 80 with no expense evidence is not shown as posted freight cost.
