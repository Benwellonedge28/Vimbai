<!-- Partnerships governing documents scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns governing documents response projection and explicit completeness. The pinned owner design declares `src/endpoints/partnerships/governing_documents.rs` at line 2267.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep a governing document's effective edition distinct from a newer draft.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Partnerships governing documents scoped read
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

**Proposed; NotRun.** A newer draft exists on the read date but is not effective; preserve the earlier effective version.
