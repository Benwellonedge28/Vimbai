<!-- Lot selection; planned design only, no implementation claimed. -->

# Ownership

This file owns Lot selection records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Require applicable policy revision and deterministic selection with tie breaker; specific identification remains auditable. Keep unresolved executed units out of delivered lots when only six of ten were independently confirmed.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Lot selection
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

**Proposed; NotRun.** **Observed acquisition, settlement and costs (NotRun).** Record externally confirmed execution for ten units at USD4 plus independently assessed USD2 fee. Custody confirms only six units delivered; preserve ten executed, six confirmed delivered and four unresolved. A cash confirmation cannot resolve the missing units. Retrying the same original trade does not duplicate execution. Accounting-recognized basis and posting require separate receipts; Investment sends neither trades nor money. Module-specific expected behavior: Require applicable policy revision and deterministic selection with tie breaker; specific identification remains auditable. Keep unresolved executed units out of delivered lots when only six of ten were independently confirmed.
