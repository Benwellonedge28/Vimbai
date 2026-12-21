<!-- Liabilities retained earnings scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns retained earnings response projection and explicit completeness. The pinned owner design declares `src/endpoints/liabilities/retained_earnings.rs` at line 1507.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A provisional period movement does not change the last closed retained-earnings cut.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Liabilities retained earnings scoped read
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

**Proposed; NotRun.** A closed 100 and a proposed increase of 15 remain separate until an owner confirms a new cut.
