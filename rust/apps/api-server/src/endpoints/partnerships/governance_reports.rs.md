<!-- Partnerships governance reports scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns governance reports response projection and explicit completeness. The pinned owner design declares `src/endpoints/partnerships/governance_reports.rs` at line 2273.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Project recorded governance outcomes separately from proposals and debate.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Partnerships governance reports scoped read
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

**Proposed; NotRun.** A pending draft resolution and adopted decision have the same title; report their different states.
