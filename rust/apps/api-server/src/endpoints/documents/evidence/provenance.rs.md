<!-- Documents evidence provenance scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns provenance response projection and explicit completeness. The pinned owner design declares `src/endpoints/documents/evidence/provenance.rs` at line 2376.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Retain the named source and edition for each provenance reference without creating verification evidence.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Documents evidence provenance scoped read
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

**Proposed; NotRun.** Two editions link to different source IDs; do not inherit provenance from the newer edition.
