<!-- Manufacturing production costs scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns production costs response projection and explicit completeness. The pinned owner design declares `src/endpoints/manufacturing/production_costs.rs` at line 2056.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep proposed versus actual cost and its production quantity denominator separate.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Manufacturing production costs scoped read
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

**Proposed; NotRun.** Two lots have equal costs but unequal output; preserve separate unit-cost denominators.
