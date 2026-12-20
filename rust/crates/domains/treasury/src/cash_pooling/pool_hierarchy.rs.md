<!-- Pool hierarchy; planned design only, no implementation claimed. -->

# Ownership

This file owns Pool hierarchy records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Reject hierarchy cycles and prevent nested pools from counting the same source participant twice.

# Integration

~~~text
Scoped positions, defined model assumptions and qualified observations
   ↓
Pool hierarchy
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

**Proposed; NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt. Module-specific expected behavior: Reject hierarchy cycles and prevent nested pools from counting the same source participant twice.
