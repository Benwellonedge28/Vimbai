<!-- Diagnostics compatibility check scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns compatibility check response projection and explicit completeness. The pinned owner design declares `src/diagnostics/compatibility_check.rs` at line 1659.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Report compatibility assessment with the compared versions instead of generic readiness.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Diagnostics compatibility check scoped read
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

**Proposed; NotRun.** A known supported pairing and an unknown edition preserve different result statuses.
