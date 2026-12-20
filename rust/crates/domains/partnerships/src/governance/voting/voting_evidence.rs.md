<!-- Retain actual consent proof independently; planned design only, no implementation claimed. -->

# Ownership

This file owns retain actual consent proof independently for VoteEvidenceId, proposal revision and recorded cut.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Do not infer transfer approval from meeting existence or valuation

# Integration

~~~text
Scoped VoteEvidenceId, proposal revision and recorded cut
   ↓
Retain actual consent proof independently
   ↓
Authorized voting evidence review
~~~

# Scalability

Page indexed scoped voting evidence records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior voting evidence unchanged.

# Serialization

Versioned scope, VoteEvidenceId, proposal revision and recorded cut, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Unapproved transfer remains pending on valuation evidence alone.
