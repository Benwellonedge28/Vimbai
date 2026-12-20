<!-- Transport energy consumption scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns consumption response projection and explicit completeness. The pinned owner design declares `src/endpoints/transport/energy/consumption.rs` at line 2130.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Record actual consumption and estimated usage with units and observed period.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Transport energy consumption scoped read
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

**Proposed; NotRun.** An estimated 40 and measured 35 are shown separately and never labelled both as measured.
