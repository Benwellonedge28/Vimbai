<!-- Runtime unavailable; planned design only, no implementation claimed. -->

# Ownership

This file owns runtime unavailable isolated qualification fixture and its recorded outcomes. The pinned owner design declares `tests/fault_injection/runtime_unavailable.rs` at line 5159.

# Does not own

This file does not own live integration, release approval, or the owning production effect.

# Invariants

Service-unavailable propagation does not convert queue acknowledgement into applied result.

# Integration

~~~text
Isolated owner doubles and a pinned synthetic request
   ↓
Runtime unavailable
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

**Proposed; NotRun.** Return unavailable with fake runtime not ready; staged job has zero owner effects and no synthetic receipt.
