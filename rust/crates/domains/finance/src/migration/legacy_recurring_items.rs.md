<!-- Legacy recurring items; planned design only, no implementation claimed. -->

# Ownership

This file owns Legacy recurring items records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Map recurring item occurrence keys without double generating qualified instances.

# Integration

~~~text
Authorized plans, versioned model assumptions and independent source evidence
   ↓
Legacy recurring items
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

**Proposed; NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Module-specific expected behavior: Map recurring item occurrence keys without double generating qualified instances.
