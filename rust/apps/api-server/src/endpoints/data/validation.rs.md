<!-- Data validation scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns validation response projection and explicit completeness. The pinned owner design declares `src/endpoints/data/validation.rs` at line 2318.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Report rule execution and failures separately from rules that were never run.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Data validation scoped read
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

**Proposed; NotRun.** Of three declared validation rules, one passes, one fails and one is unavailable; display all three states.
