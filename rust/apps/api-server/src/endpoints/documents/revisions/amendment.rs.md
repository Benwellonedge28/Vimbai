<!-- Documents revisions amendment scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns amendment response projection and explicit completeness. The pinned owner design declares `src/endpoints/documents/revisions/amendment.rs` at line 2384.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

An amendment proposal must not replace original issued document content on read.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Documents revisions amendment scoped read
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

**Proposed; NotRun.** Edition A is issued; amendment B is proposed, so current issued read stays on A.
