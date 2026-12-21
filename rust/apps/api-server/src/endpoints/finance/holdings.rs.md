<!-- Finance holdings scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns holdings response projection and explicit completeness. The pinned owner design declares `src/endpoints/finance/holdings.rs` at line 1542.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Read position quantity at a named cutoff without implying a trade or settlement.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Finance holdings scoped read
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

**Proposed; NotRun.** A draft order for 10 units does not change the verified holding of 25 units.
