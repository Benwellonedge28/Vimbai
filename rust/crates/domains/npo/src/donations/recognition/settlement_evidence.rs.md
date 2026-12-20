<!-- Confirm exact receipt evidence independently; planned design only, no implementation claimed. -->

# Ownership

This file owns confirm exact receipt evidence independently for PledgeId, verified receipt and value cut.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Pledge maturity is not settlement evidence

# Integration

~~~text
Scoped PledgeId, verified receipt and value cut
   ↓
Confirm exact receipt evidence independently
   ↓
Authorized settlement evidence review
~~~

# Scalability

Page indexed scoped settlement evidence records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior settlement evidence unchanged.

# Serialization

Versioned scope, PledgeId, verified receipt and value cut, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD30 verified leaves USD70 outstanding.
