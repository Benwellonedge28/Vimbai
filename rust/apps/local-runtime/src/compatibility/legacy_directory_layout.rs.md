<!-- Compatibility legacy directory layout scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy directory layout response projection and explicit completeness. The pinned owner design declares `src/compatibility/legacy_directory_layout.rs` at line 1735.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Retain discovered legacy layout and candidate normalized layout separately in a non-mutating comparison.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Compatibility legacy directory layout scoped read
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

**Proposed; NotRun.** A named legacy folder differs from the current layout and remains unchanged after the comparison.
