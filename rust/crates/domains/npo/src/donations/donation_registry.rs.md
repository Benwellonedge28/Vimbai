<!-- Index donation proof separately from pledges; planned design only, no implementation claimed. -->

# Ownership

This file owns index donation proof separately from pledges for PledgeRef, ReceiptId and confirmed source scope.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Due pledges do not create receipt entries

# Integration

~~~text
Scoped PledgeRef, ReceiptId and confirmed source scope
   ↓
Index donation proof separately from pledges
   ↓
Authorized donation registry review
~~~

# Scalability

Page indexed scoped donation registry records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior donation registry unchanged.

# Serialization

Versioned scope, PledgeRef, ReceiptId and confirmed source scope, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** One USD30 verified receipt under USD100 pledge only.
