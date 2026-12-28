<!-- Debit failure; planned design only, no implementation claimed. -->

# Ownership

This file owns Debit failure records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Failure evidence must identify exact occurrence and source, not infer no debit from unknown reply.

# Integration

~~~text
Qualified original statement or observation, reviewed metadata and scoped authority
   ↓
Debit failure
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Module-specific expected behavior: Failure evidence must identify exact occurrence and source, not infer no debit from unknown reply.
