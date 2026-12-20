<!-- Finance investment income scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns investment income response projection and explicit completeness. The pinned owner design declares `src/endpoints/finance/investment_income.rs` at line 1544.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep estimated and received income separate under one currency and period.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Finance investment income scoped read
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

**Proposed; NotRun.** An expected dividend and no confirmed receipt displays expected income only, with no cash proof.
