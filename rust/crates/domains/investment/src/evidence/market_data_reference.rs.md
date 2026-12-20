<!-- Market data reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Market data reference records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Preserve provider revision, quoted amount and units, observation/received cuts, freshness and access restrictions. Restore an unconfirmed offline observation under changed owner policy without promoting it to a financial effect.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Market data reference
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

**Proposed; NotRun.** **Offline recovery and official financial effects (NotRun).** Capture external transaction receipt while offline with policy revision 4. Current owner rejects application in revision 5; retain unconfirmed observation but no authoritative mutation. If a separate operation did commit before response loss, resolve original ID exactly once. A corresponding Accounting proposal is not posting; require matched durable Ledger Services receipt. Replay while preserving the historic cutoff. Module-specific expected behavior: Preserve provider revision, quoted amount and units, observation/received cuts, freshness and access restrictions. Restore an unconfirmed offline observation under changed owner policy without promoting it to a financial effect.
