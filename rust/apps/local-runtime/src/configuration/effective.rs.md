<!-- Configuration effective scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns effective response projection and explicit completeness. The pinned owner design declares `src/configuration/effective.rs` at line 546.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Return the final effective configuration with source and edition for each observed value.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Configuration effective scoped read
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

**Proposed; NotRun.** A user value overrides a default; query reports the user source rather than tagging the value default.
