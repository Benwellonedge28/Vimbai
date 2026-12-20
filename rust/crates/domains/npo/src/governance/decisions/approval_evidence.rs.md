<!-- Verify current approval scope without effect; planned design only, no implementation claimed. -->

# Ownership

This file owns verify current approval scope without effect for DecisionDigest, BoardEdition and approved action.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

No approving an updated intent with old evidence

# Integration

~~~text
Scoped DecisionDigest, BoardEdition and approved action
   ↓
Verify current approval scope without effect
   ↓
Authorized approval evidence review
~~~

# Scalability

Page indexed scoped approval evidence records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior approval evidence unchanged.

# Serialization

Versioned scope, DecisionDigest, BoardEdition and approved action, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Decision replay against new board fails; prior history kept.
