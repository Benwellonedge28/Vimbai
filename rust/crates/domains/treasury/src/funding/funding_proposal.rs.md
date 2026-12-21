<!-- Funding proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns Funding proposal records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Treat funding option as advisory only; cannot authorize funds, submit an application or create credit.

# Integration

~~~text
Scoped positions, defined model assumptions and qualified observations
   ↓
Funding proposal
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

**Proposed; NotRun.** A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately. Module-specific expected behavior: Treat funding option as advisory only; cannot authorize funds, submit an application or create credit.
