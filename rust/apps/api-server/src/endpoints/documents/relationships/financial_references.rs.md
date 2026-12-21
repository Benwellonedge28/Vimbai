<!-- Documents relationships financial references scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns financial references response projection and explicit completeness. The pinned owner design declares `src/endpoints/documents/relationships/financial_references.rs` at line 2390.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A linked proposed financial record is not a posted financial effect.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Documents relationships financial references scoped read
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

**Proposed; NotRun.** A document references a draft journal with no posted receipt; show the draft reference only.
