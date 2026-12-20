<!-- Data datasets scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns datasets response projection and explicit completeness. The pinned owner design declares `src/endpoints/data/datasets.rs` at line 2314.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A dataset listing reports edition and completeness, not verification of rows it could not read.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Data datasets scoped read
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

**Proposed; NotRun.** One registered dataset has a missing partition; show its descriptor but report incomplete coverage.
