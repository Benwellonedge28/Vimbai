<!-- Incompatible restore; planned design only, no implementation claimed. -->

# Ownership

This file owns incompatible restore isolated qualification fixture and its recorded outcomes. The pinned owner design declares `tests/restoration/incompatible_restore.rs` at line 2987.

# Does not own

This file does not own live integration, release approval, or the owning production effect.

# Invariants

Schema-incompatible restore is staged only; prior active state remains distinct.

# Integration

~~~text
Isolated owner doubles and a pinned synthetic request
   ↓
Incompatible restore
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

**Proposed; NotRun.** Offer backup edition B to edition-A-compatible fake, retain active A and no readiness claim for B.
