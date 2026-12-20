<!-- Audit working papers scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns working papers response projection and explicit completeness. The pinned owner design declares `src/endpoints/audit/working_papers.rs` at line 2299.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Retain the checked population and exclusions on each working paper.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Audit working papers scoped read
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

**Proposed; NotRun.** An evidence set has 12 records with 2 exclusions; show tested coverage as 10 of 12, not 12 of 12.
