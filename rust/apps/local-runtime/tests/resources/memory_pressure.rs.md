<!-- Memory pressure; planned design only, no implementation claimed. -->

# Ownership

This file owns memory pressure isolated qualification fixture and its recorded outcomes. The pinned owner design declares `tests/resources/memory_pressure.rs` at line 3007.

# Does not own

This file does not own live integration, release approval, or the owning production effect.

# Invariants

Memory pressure reduces budgets but does not erase qualified records or hide partial coverage.

# Integration

~~~text
Isolated owner doubles and a pinned synthetic request
   ↓
Memory pressure
   ↓
Qualification harness and independently observed owner result
~~~

# Scalability

No semantic cap on qualifying evidence; deliberately vary configured fixture limits and preserve continuation.

# Determinism

Freeze isolated source revision, original operation ID, fixture sequence and owner counter readings.

# Resource safety

Use safe Rust and local substitutes only. Do not contact third parties or affect real business records.

# Errors

Distinguish a test harness defect, unsupported fixture, unavailable dependency and mismatched expected result.

# Serialization

Record fixture version, scoped request and expected versus actual evidence with qualified outcome; no new runtime format.

# Testing

**Proposed; NotRun.** When a bounded fake budget runs out, emit incomplete plus cursor C2 without removing committed prefix.
