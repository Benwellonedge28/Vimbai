<!-- Compatibility legacy arguments scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy arguments response projection and explicit completeness. The pinned owner design declares `src/compatibility/legacy_arguments.rs` at line 1732.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep recognized legacy options and unknown options distinct instead of silently remapping unknown values.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Compatibility legacy arguments scoped read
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

**Proposed; NotRun.** One recognized legacy argument resolves to its documented equivalent; one unknown argument reports unsupported.
