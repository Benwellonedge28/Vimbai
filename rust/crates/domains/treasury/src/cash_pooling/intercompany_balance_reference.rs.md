<!-- Intercompany balance reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Intercompany balance reference records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Retain both owner IDs and source revisions so pairs with equal opposite balances cannot substitute.

# Integration

~~~text
Scoped positions, defined model assumptions and qualified observations
   ↓
Intercompany balance reference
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

**Proposed; NotRun.** Equal totals with different currency and fiscal-year associations fail qualification. Existing readers remain active until reviewed scoped mappings reconcile. Module-specific expected behavior: Retain both owner IDs and source revisions so pairs with equal opposite balances cannot substitute.
