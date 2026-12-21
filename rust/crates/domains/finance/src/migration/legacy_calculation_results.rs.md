<!-- Legacy calculation results; planned design only, no implementation claimed. -->

# Ownership

This file owns Legacy calculation results records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Copy legacy result separately from qualified result; never upgrade unknown evidence into observed zero.

# Integration

~~~text
Authorized plans, versioned model assumptions and independent source evidence
   ↓
Legacy calculation results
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

**Proposed; NotRun.** An unevaluated performance series is not displayed as 0%; revoking access removes even stale titles from a qualified view. Module-specific expected behavior: Copy legacy result separately from qualified result; never upgrade unknown evidence into observed zero.
