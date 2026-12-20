<!-- Reporting management segment reporting scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns segment reporting response projection and explicit completeness. The pinned owner design declares `src/endpoints/reporting/management/segment_reporting.rs` at line 1864.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

Keep a segment's period and consolidation boundary on every rollup.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Reporting management segment reporting scoped read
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

**Proposed; NotRun.** A branch appears in both a management segment and its umbrella; aggregation must not double-count it.
