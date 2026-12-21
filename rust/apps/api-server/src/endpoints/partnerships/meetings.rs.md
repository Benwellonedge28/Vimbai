<!-- Partnerships meetings scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns meetings response projection and explicit completeness. The pinned owner design declares `src/endpoints/partnerships/meetings.rs` at line 2269.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Separate scheduled meeting metadata and actual meeting record.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Partnerships meetings scoped read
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

**Proposed; NotRun.** An event invitation exists with no attendance record; show scheduled, not held.
