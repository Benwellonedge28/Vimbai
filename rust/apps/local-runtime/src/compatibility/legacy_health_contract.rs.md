<!-- Compatibility legacy health contract scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy health contract response projection and explicit completeness. The pinned owner design declares `src/compatibility/legacy_health_contract.rs` at line 1737.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Project old health response representations without turning unknown into healthy.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Compatibility legacy health contract scoped read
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

**Proposed; NotRun.** An unknown modern observation maps to the legacy unknown representation rather than success.
