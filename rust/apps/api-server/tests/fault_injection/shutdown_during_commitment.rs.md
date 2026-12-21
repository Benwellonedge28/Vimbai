<!-- Shutdown during commitment; planned design only, no implementation claimed. -->

# Ownership

This file owns shutdown during commitment isolated qualification fixture and its recorded outcomes. The pinned owner design declares `tests/fault_injection/shutdown_during_commitment.rs` at line 5175.

# Does not own

This file does not own live integration, release approval, or the owning production effect.

# Invariants

Stopping the wait neither cancels a committed owner result nor establishes one for unknown outcomes.

# Integration

~~~text
Isolated owner doubles and a pinned synthetic request
   ↓
Shutdown during commitment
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

**Proposed; NotRun.** Signal stop after fake commit but before reply; recorded receipt remains R1 and restart never creates R2.
