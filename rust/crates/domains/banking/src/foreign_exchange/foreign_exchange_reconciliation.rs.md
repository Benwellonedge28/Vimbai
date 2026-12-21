<!-- Foreign exchange reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Foreign exchange reconciliation records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Equal value can still mismatch source currency, pair direction or scope.

# Integration

~~~text
Qualified original statement or observation, reviewed metadata and scoped authority
   ↓
Foreign exchange reconciliation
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged. Module-specific expected behavior: Equal value can still mismatch source currency, pair direction or scope.
