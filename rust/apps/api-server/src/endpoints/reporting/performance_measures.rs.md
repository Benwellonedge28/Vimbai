<!-- Reporting performance measures scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns performance measures response projection and explicit completeness. The pinned owner design declares `src/endpoints/reporting/performance_measures.rs` at line 1880.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Preserve measure units and denominator basis on each result.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Reporting performance measures scoped read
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

**Proposed; NotRun.** Two equal ratios with different denominators are retained as distinct measurements with their basis.
