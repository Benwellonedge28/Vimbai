<!-- Reporting management performance reporting scoped read; planned design only, no implementation claimed. -->

# Ownership

This file owns performance reporting response projection and explicit completeness. The pinned owner design declares `src/endpoints/reporting/management/performance_reporting.rs` at line 1865.

# Does not own

This file does not own production mutations, financial recommendations, domain authority or settlement.

# Invariants

A performance result retains its actual cohort and excludes incomparable baselines.

# Integration

~~~text
Synthetic typed source records pinned to an edition
   ↓
Reporting management performance reporting scoped read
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

**Proposed; NotRun.** Two divisions have differing quarter windows; show comparison unavailable despite matching totals.
