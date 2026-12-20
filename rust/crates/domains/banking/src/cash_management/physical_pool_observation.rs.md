<!-- Physical pool observation; planned design only, no implementation claimed. -->

# Ownership

This file owns Physical pool observation records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Qualified movement only if both observed leg roles are identified.

# Integration

~~~text
Qualified original statement or observation, reviewed metadata and scoped authority
   ↓
Physical pool observation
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

**Proposed; NotRun.** A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Module-specific expected behavior: Qualified movement only if both observed leg roles are identified.
