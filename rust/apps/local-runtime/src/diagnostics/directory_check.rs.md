<!-- Diagnostics directory check scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns directory check response projection and explicit completeness. The pinned owner design declares `src/diagnostics/directory_check.rs` at line 1652.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

An observed directory listing and a directory that could not be inspected are not equivalent.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Diagnostics directory check scoped read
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

**Proposed; NotRun.** A synthetic empty result and an unavailable directory stay distinguishable and never alter storage.
