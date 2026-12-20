<!-- Report exact contributed and outstanding group position; planned design only, no implementation claimed. -->

# Ownership

This file owns report exact contributed and outstanding group position for PoolCut, contributions receipts and obligation refs.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Pool projection may not execute payout

# Integration

~~~text
Scoped PoolCut, contributions receipts and obligation refs
   ↓
Report exact contributed and outstanding group position
   ↓
Authorized pool position review
~~~

# Scalability

Page indexed scoped pool position records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior pool position unchanged.

# Serialization

Versioned scope, PoolCut, contributions receipts and obligation refs, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD40 proven and USD20 pending blocks proposed USD60 payout.
