<!-- Direct debit reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Direct debit reconciliation records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Occurrence matching retains multiple candidates without guessing.

# Integration

~~~text
Qualified original statement or observation, reviewed metadata and scoped authority
   ↓
Direct debit reconciliation
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream scoped source records at pinned cut, reporting incomplete coverage explicitly.

# Determinism

Pin exact values, evidence role, source revision, authorized scope, and deterministic key ordering.

# Resource safety

Use Safe Rust, checked resources and cooperative cancellation; scoped reads never authorize external writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, or NotEvaluated.

# Serialization

Version original IDs, exact typed amounts, timestamp roles and outcome qualifiers.

# Testing

**Proposed; NotRun.** Two USD 30 statement rows share a reference; without independent distinguishing evidence no automatic choice is made. An existing accepted match prevents replay from assigning the same entry again. Module-specific expected behavior: Occurrence matching retains multiple candidates without guessing.
