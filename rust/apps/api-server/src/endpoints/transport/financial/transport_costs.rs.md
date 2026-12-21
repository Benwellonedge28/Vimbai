<!-- Transport financial transport costs scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns transport costs response projection and explicit completeness. The pinned owner design declares `src/endpoints/transport/financial/transport_costs.rs` at line 2144.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Bind reported cost to verified trip scope and cost basis.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Transport financial transport costs scoped read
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

**Proposed; NotRun.** An estimated route cost and finalized trip cost share their display label but cannot be substituted.
