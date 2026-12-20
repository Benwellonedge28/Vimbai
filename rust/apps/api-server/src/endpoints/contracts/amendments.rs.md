<!-- Contracts amendments scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns amendments response projection and explicit completeness. The pinned owner design declares `src/endpoints/contracts/amendments.rs` at line 2180.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Separate proposed amendment text from owner-confirmed effective terms.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Contracts amendments scoped read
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

**Proposed; NotRun.** A proposed extension changes the end date; current agreement view retains the original date.
