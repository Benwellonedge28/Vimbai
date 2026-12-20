<!-- Unbalanced journal rejection; planned design only, no implementation claimed. -->

# Ownership

This file owns unbalanced journal rejection isolated qualification fixture and its recorded outcomes. The pinned owner design declares `tests/financial_integrity/unbalanced_journal_rejection.rs` at line 5130.

# Does not own

This file does not own live integration, release approval, or the owning production effect.

# Invariants

The API cannot fill rejected journal lines or turn a failed request into confirmed posting.

# Integration

~~~text
Isolated owner doubles and a pinned synthetic request
   ↓
Unbalanced journal rejection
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

**Proposed; NotRun.** Fake owner refuses USD12 debits and USD11.99 credits; API preserves lines and returns reason and no receipt.
