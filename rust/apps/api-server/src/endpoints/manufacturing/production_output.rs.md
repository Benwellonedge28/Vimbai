<!-- Manufacturing production output scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns production output response projection and explicit completeness. The pinned owner design declares `src/endpoints/manufacturing/production_output.rs` at line 2050.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Show reported output separately from owner-confirmed accepted stock.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Manufacturing production output scoped read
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

**Proposed; NotRun.** Ten proposed finished items and seven accepted items yield distinct counts, not ten accepted.
