<!-- Exact monetary wire; planned design only, no implementation claimed. -->

# Ownership

This file owns exact monetary wire isolated qualification fixture and its recorded outcomes. The pinned owner design declares `tests/financial_integrity/exact_monetary_wire.rs` at line 5128.

# Does not own

This file does not own live integration, release approval, or the owning production effect.

# Invariants

Preserve exact decimal and currency across encoding; unsupported precision must not silently round.

# Integration

~~~text
Isolated owner doubles and a pinned synthetic request
   ↓
Exact monetary wire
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

**Proposed; NotRun.** Round-trip synthetic USD123456789012345678901.550001, then refuse unsupported precision at the owner without altering decimal.
