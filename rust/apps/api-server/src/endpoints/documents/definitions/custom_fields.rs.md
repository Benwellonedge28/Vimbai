<!-- Documents definitions custom fields scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns custom fields response projection and explicit completeness. The pinned owner design declares `src/endpoints/documents/definitions/custom_fields.rs` at line 2349.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Read field definition edition separately from values entered on a document.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Documents definitions custom fields scoped read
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

**Proposed; NotRun.** Renaming a current custom field leaves historical field ID and archived value intact.
