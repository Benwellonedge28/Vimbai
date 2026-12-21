<!-- Mandate revocation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Mandate revocation reference records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Revocation evidence disables reliance on historical interval for present access.

# Integration

~~~text
Qualified original statement or observation, reviewed metadata and scoped authority
   ↓
Mandate revocation reference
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

**Proposed; NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope. Module-specific expected behavior: Revocation evidence disables reliance on historical interval for present access.
