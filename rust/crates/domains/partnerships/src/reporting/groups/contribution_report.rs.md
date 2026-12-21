<!-- Distinguish group pledges and confirmed amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish group pledges and confirmed amounts for PoolId, pledged totals and qualified receipts.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Unreceived cash cannot be counted available

# Integration

~~~text
Scoped PoolId, pledged totals and qualified receipts
   ↓
Distinguish group pledges and confirmed amounts
   ↓
Authorized contribution report review
~~~

# Scalability

Page indexed scoped contribution report records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior contribution report unchanged.

# Serialization

Versioned scope, PoolId, pledged totals and qualified receipts, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD60 pledged and USD40 confirmed separately reported.
