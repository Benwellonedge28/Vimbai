<!-- Freeze issued snapshot and deny stale audience; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze issued snapshot and deny stale audience for SnapshotId, original generation evidence and disclosure grant.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Retained reviewed snapshot must not bypass later revocation

# Integration

~~~text
Scoped SnapshotId, original generation evidence and disclosure grant
   ↓
Freeze issued snapshot and deny stale audience
   ↓
Authorized reporting snapshot review
~~~

# Scalability

Page indexed scoped reporting snapshot records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior reporting snapshot unchanged.

# Serialization

Versioned scope, SnapshotId, original generation evidence and disclosure grant, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked recipient cannot find report via search.
