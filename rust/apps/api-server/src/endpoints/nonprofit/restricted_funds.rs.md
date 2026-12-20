<!-- Nonprofit restricted funds scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns restricted funds response projection and explicit completeness. The pinned owner design declares `src/endpoints/nonprofit/restricted_funds.rs` at line 2241.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Separate restricted balances by their original purpose and currency.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Nonprofit restricted funds scoped read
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

**Proposed; NotRun.** Two distinct restricted projects both have 100; one project's balance cannot qualify the other project's spend.
